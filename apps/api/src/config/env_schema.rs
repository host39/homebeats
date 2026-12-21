//! API configuration parsed from environment variables. See `docs/env.md`.

use std::path::PathBuf;
use std::time::Duration;

use homebeats_core::{Environment, LogLevel};
use homebeats_database::{DbConfig, Env, EnvError, EnvParser};
use homebeats_middleware::origin;
use homebeats_security::SecretKey;

use crate::helpers::auth::IdentityConfig;

const MEGABYTE: u64 = 1024 * 1024;
/// The public value in `.env.sample`. A server that carries it was set up from the sample.
const SAMPLE_SECRET_KEY: &str = "F-IT36F8Z_57aRhhK5FD_BTzmjLHuD-wEHHcb5b0Gxo";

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
    /// Signs media tickets.
    pub secret_key: SecretKey,
    pub music_dir: PathBuf,
    /// Time between scans of the music folder; `None` scans at startup only.
    pub scan_interval: Option<Duration>,
    pub max_upload_bytes: u64,
}

impl AppConfig {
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
        let identity = IdentityConfig::parse(env);
        for field in identity.as_ref().err().into_iter().flatten() {
            parser.reject(field);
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
        })
    }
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

    fn env(extra: &[(&str, &str)]) -> Env {
        let setup = opaque_setup();
        DB.iter()
            .chain(&[
                ("SECRET_KEY", "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"),
                ("MUSIC_DIR", "/music"),
                ("AUTH_OPAQUE_SETUP", setup.as_str()),
                ("AUTH_ENCRYPTION_KEY", ENCRYPTION_KEY),
            ])
            .chain(extra)
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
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
            ["SECRET_KEY", "MUSIC_DIR", "AUTH_OPAQUE_SETUP"]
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
