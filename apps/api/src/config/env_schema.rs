//! API configuration parsed from environment variables. See `docs/env.md`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use homebeats_core::{DomainResult, Environment, LogLevel, MusicCatalog, SourceImporter};
use homebeats_database::{DbConfig, Env, EnvError, EnvParser};
use homebeats_importer::YtDlp;
use homebeats_lookup::PublicCatalog;
use homebeats_middleware::origin;
use homebeats_security::SecretKey;

use crate::helpers::auth::IdentityConfig;

const MEGABYTE: u64 = 1024 * 1024;
/// The public value in `.env.sample`. A server that carries it was set up from the sample.
const SAMPLE_SECRET_KEY: &str = "F-IT36F8Z_57aRhhK5FD_BTzmjLHuD-wEHHcb5b0Gxo";

/// RSAuth's secrets in `.env.sample`, which everyone can read.
const SAMPLE_AUTH: [(&str, &str); 4] = [
    ("AUTH_SETUP_TOKEN", "local-setup-token-change-me"),
    (
        "AUTH_ENCRYPTION_KEY",
        "coPhPUmfwHiNdIiiLHKokt1xVSmhUYOZqlhDK5NImmk",
    ),
    ("AUTH_OPAQUE_SETUP", SAMPLE_OPAQUE_SETUP),
    ("AUTH_OPAQUE_SETUP_PREVIOUS", SAMPLE_OPAQUE_SETUP),
];
const SAMPLE_OPAQUE_SETUP: &str = "opaque-v1:qldCe-DjZpkgDRz2aoh7_1BLKyr4UPIMLPVb0q8zkdWyun07SEZbWsbAPO9vebFiDA_YR1Ks0mV_yNzN_uPbgENnHYtvv6oUg_lbtHm7ELvfplFER2yJ9F8BnrP1iloG9APH5ZSIccgoWA11oTr49UbaN2UKxLFddH4JRhy74Ec";

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub environment: Environment,
    pub host: String,
    pub port: u16,
    pub log_level: LogLevel,
    pub auto_migrate: bool,
    /// Exact origins browsers may call the API from, besides localhost in `local`.
    pub cors_allowed_origins: Vec<String>,
    pub db: DbConfig,
    pub identity: IdentityConfig,
    /// Seals media tickets.
    pub secret_key: SecretKey,
    pub music_dir: PathBuf,
    /// Time between scans of the music folder; `None` scans at startup only.
    pub scan_interval: Option<Duration>,
    pub max_upload_bytes: u64,
    pub lookups: Option<LookupConfig>,
    /// The yt-dlp program; `None` turns imports off.
    pub import_program: Option<PathBuf>,
    /// The built web app; `None` serves the API only.
    pub web_dir: Option<PathBuf>,
}

/// Lookups in public music databases.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LookupConfig {
    /// Address or page of the operator, sent to MusicBrainz with each lookup.
    pub contact: Option<String>,
}

impl AppConfig {
    /// The databases lookups ask, unless they are turned off.
    pub fn catalog(&self) -> DomainResult<Option<Arc<dyn MusicCatalog>>> {
        let Some(lookups) = &self.lookups else {
            return Ok(None);
        };
        let catalog = PublicCatalog::new(lookups.contact.as_deref())?;
        Ok(Some(Arc::new(catalog)))
    }

    /// The program that imports from websites, when the operator installed one.
    pub fn importer(&self) -> DomainResult<Option<Arc<dyn SourceImporter>>> {
        let Some(program) = &self.import_program else {
            return Ok(None);
        };
        // Beside the uploads being received, on the disk that holds the music.
        let work = self.music_dir.join(".homebeats/imports");
        let importer = YtDlp::new(program.clone(), work, self.max_upload_bytes)?;
        Ok(Some(Arc::new(importer)))
    }

    pub fn parse(env: &Env) -> Result<Self, EnvError> {
        let mut parser = EnvParser::new(env);
        let environment = parser.parse::<Environment>("ENVIRONMENT");
        let host = parser
            .optional("HOST")
            .unwrap_or_else(|| "127.0.0.1".to_owned());
        let port = parser.parse_or::<u16>("PORT", 3000);
        let log_level = parser.parse_or("LOG_LEVEL", LogLevel::Info);
        let auto_migrate = parser.parse_or("AUTO_MIGRATE", true);
        let cors_entries = parser
            .optional("CORS_ALLOWED_ORIGINS")
            .map(|value| comma_list(&value))
            .unwrap_or_default();
        let cors_allowed_origins: Vec<String> = cors_entries
            .iter()
            .filter_map(|entry| origin(entry))
            .collect();

        if port == 0 {
            parser.reject("PORT");
        }
        // One bad entry refuses the whole list, so a typo never narrows or widens it unnoticed.
        if cors_allowed_origins.len() != cors_entries.len() {
            parser.reject("CORS_ALLOWED_ORIGINS");
        }
        let secret_key = parser
            .optional("SECRET_KEY")
            .filter(|text| environment.is_local() || text != SAMPLE_SECRET_KEY)
            .and_then(|text| SecretKey::parse(&text));
        if secret_key.is_none() {
            parser.reject("SECRET_KEY");
        }
        let music_dir = parser.required("MUSIC_DIR");
        let scan_minutes = parser.parse_or::<u64>("SCAN_INTERVAL_MINUTES", 15);
        let max_upload_mb = parser.parse_or::<u64>("MAX_UPLOAD_MB", 1024);
        let lookups = parser.parse_or("MUSIC_LOOKUPS", true);
        let contact = parser.optional("MUSIC_LOOKUPS_CONTACT");
        // It becomes part of a request header.
        if contact
            .as_deref()
            .is_some_and(|text| !text.chars().all(|letter| matches!(letter, ' '..='~')))
        {
            parser.reject("MUSIC_LOOKUPS_CONTACT");
        }
        let import_program = parser.optional("IMPORT_PROGRAM");
        let web_dir = parser.optional("WEB_DIR").map(PathBuf::from);
        if web_dir.as_deref().is_some_and(|dir| !is_bundle(dir)) {
            parser.reject("WEB_DIR");
        }
        let identity = IdentityConfig::parse(env);
        for field in identity.as_ref().err().into_iter().flatten() {
            parser.reject(field);
        }
        if !environment.is_local() {
            for (name, sample) in SAMPLE_AUTH {
                // RSAuth also reads padded base64url.
                let value = parser.optional(name).unwrap_or_default();
                if value.trim_end_matches('=') == sample {
                    parser.reject(name);
                }
            }
        }
        parser.finish("api.config.env.invalid")?;
        // `finish` failed when either was rejected.
        let (Some(secret_key), Ok(identity)) = (secret_key, identity) else {
            unreachable!("the parser rejected these variables")
        };

        Ok(Self {
            environment,
            host,
            port,
            log_level,
            auto_migrate,
            cors_allowed_origins,
            db: DbConfig::parse(env)?,
            identity,
            secret_key,
            music_dir: music_dir.into(),
            scan_interval: (scan_minutes > 0).then(|| Duration::from_secs(scan_minutes * 60)),
            max_upload_bytes: max_upload_mb.saturating_mul(MEGABYTE),
            lookups: lookups.then_some(LookupConfig { contact }),
            import_program: import_program.map(PathBuf::from),
            web_dir,
        })
    }
}

fn is_bundle(dir: &Path) -> bool {
    dir.join("index.html").is_file()
}

fn comma_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helpers::auth::testing::{ENCRYPTION_KEY, opaque_setup};

    const DB: [(&str, &str); 5] = [
        ("DB_HOST", "localhost"),
        ("DB_PORT", "5432"),
        ("DB_NAME", "homebeats"),
        ("DB_USER", "postgres"),
        ("DB_PASSWORD", "postgres"),
    ];
    const PUBLIC_URL: (&str, &str) = ("AUTH_PUBLIC_URL", "https://music.example.com");

    fn env(extra: &[(&str, &str)]) -> Env {
        let setup = opaque_setup();
        DB.iter()
            .chain(&[
                ("SECRET_KEY", "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"),
                ("MUSIC_DIR", "/music"),
                ("AUTH_OPAQUE_SETUP", setup.as_str()),
                ("AUTH_ENCRYPTION_KEY", ENCRYPTION_KEY),
                PUBLIC_URL,
            ])
            .chain(extra)
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn refuses_the_sample_auth_secrets_outside_local() {
        let sample = include_str!("../../.env.sample");
        for (name, value) in SAMPLE_AUTH {
            let parse = |environment| {
                AppConfig::parse(&env(&[("ENVIRONMENT", environment), (name, value)]))
            };
            assert!(parse("local").is_ok(), "{name}");
            assert_eq!(parse("production").expect_err("refused").fields, [name]);
            assert!(sample.contains(&format!("{}={value}\n", name.trim_end_matches("_PREVIOUS"))));
        }
    }

    #[test]
    fn applies_defaults() {
        let config = AppConfig::parse(&env(&[("ENVIRONMENT", "local")])).expect("valid");
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 3000);
        assert_eq!(config.log_level, LogLevel::Info);
        assert!(config.auto_migrate);
        assert!(config.cors_allowed_origins.is_empty());
        assert_eq!(config.scan_interval, Some(Duration::from_secs(15 * 60)));
        assert_eq!(config.max_upload_bytes, 1024 * MEGABYTE);
        assert_eq!(config.lookups, Some(LookupConfig { contact: None }));
    }

    #[test]
    fn parses_auto_migrate() {
        let parse = |value| {
            AppConfig::parse(&env(&[
                ("ENVIRONMENT", "production"),
                ("AUTO_MIGRATE", value),
            ]))
        };
        assert!(parse("true").expect("enabled").auto_migrate);
        assert!(!parse("false").expect("manual mode").auto_migrate);
        assert_eq!(
            parse("never").expect_err("invalid").fields,
            ["AUTO_MIGRATE"]
        );
    }

    #[test]
    fn requires_the_secrets_and_the_music_folder() {
        let env: Env = DB
            .iter()
            .chain(&[("ENVIRONMENT", "production")])
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        let error = AppConfig::parse(&env).expect_err("incomplete");
        assert_eq!(
            error.fields,
            [
                "SECRET_KEY",
                "MUSIC_DIR",
                "AUTH_PUBLIC_URL",
                "AUTH_OPAQUE_SETUP"
            ]
        );
    }

    #[test]
    fn names_settings_without_effect() {
        let error = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "local"),
            ("AUTH_OIDC_ISSUER", "https://auth.example.com"),
            ("AUTH_REGISTRATON", "open"),
        ]))
        .expect_err("refused");
        assert_eq!(
            error.to_string(),
            "api.config.env.invalid AUTH_OIDC_ISSUER (nothing enabled uses it), \
             AUTH_REGISTRATON (unknown, did you mean AUTH_REGISTRATION?)"
        );
    }

    #[test]
    fn refuses_the_sample_secret_outside_local() {
        let parse = |environment| {
            AppConfig::parse(&env(&[
                ("ENVIRONMENT", environment),
                ("SECRET_KEY", SAMPLE_SECRET_KEY),
            ]))
        };
        assert!(parse("local").is_ok());
        assert_eq!(
            parse("production").expect_err("refused").fields,
            ["SECRET_KEY"]
        );
    }

    #[test]
    fn scans_once_when_the_interval_is_zero() {
        let config = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "local"),
            ("SCAN_INTERVAL_MINUTES", "0"),
        ]))
        .expect("valid");
        assert_eq!(config.scan_interval, None);
    }

    #[test]
    fn parses_lookups() {
        let parse =
            |name, value| AppConfig::parse(&env(&[("ENVIRONMENT", "local"), (name, value)]));
        let off = parse("MUSIC_LOOKUPS", "false").expect("valid");
        assert!(off.catalog().expect("built").is_none());
        let contact = "https://music.example.com";
        let named = parse("MUSIC_LOOKUPS_CONTACT", contact).expect("valid");
        assert!(named.catalog().expect("built").is_some());
        let error = parse("MUSIC_LOOKUPS_CONTACT", "two\nlines").expect_err("refused");
        assert_eq!(error.fields, ["MUSIC_LOOKUPS_CONTACT"]);
    }

    #[test]
    fn the_web_folder_must_hold_the_app() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let path = folder.path().to_str().expect("UTF-8");
        let parse = || AppConfig::parse(&env(&[("ENVIRONMENT", "local"), ("WEB_DIR", path)]));
        assert_eq!(parse().expect_err("empty").fields, ["WEB_DIR"]);
        std::fs::write(folder.path().join("index.html"), "").expect("written");
        assert_eq!(
            parse().expect("valid").web_dir.as_deref(),
            Some(folder.path())
        );
    }

    #[test]
    fn reports_invalid_values() {
        let error = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "qa"),
            ("PORT", "http"),
            ("LOG_LEVEL", "loud"),
        ]))
        .expect_err("invalid");
        assert_eq!(error.fields, vec!["ENVIRONMENT", "PORT", "LOG_LEVEL"]);
    }

    #[test]
    fn splits_cors_origins() {
        let config = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "local"),
            (
                "CORS_ALLOWED_ORIGINS",
                "https://app.example.com, tauri://localhost,",
            ),
        ]))
        .expect("valid");
        assert_eq!(
            config.cors_allowed_origins,
            vec!["https://app.example.com", "tauri://localhost"]
        );
    }

    #[test]
    fn refuses_cors_entries_that_are_not_origins() {
        let error = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "local"),
            (
                "CORS_ALLOWED_ORIGINS",
                "https://app.example.com,.example.org",
            ),
        ]))
        .expect_err("refused");
        assert_eq!(error.fields, vec!["CORS_ALLOWED_ORIGINS"]);
    }
}
