//! Parameters of a request, from its address and its form.

use homebeats_core::PlayerProof;
use uuid::Uuid;

use crate::routes::subsonic::answer::{Failure, Format};

/// What an id stands for. Ids of the library are the same in every kind, so a prefix tells
/// them apart where the protocol takes any.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Item {
    Artist(Uuid),
    Album(Uuid),
    Track(Uuid),
    Playlist(Uuid),
}

impl Item {
    pub fn text(self) -> String {
        let (prefix, id) = match self {
            Self::Artist(id) => ("ar", id),
            Self::Album(id) => ("al", id),
            Self::Track(id) => ("tr", id),
            Self::Playlist(id) => ("pl", id),
        };
        format!("{prefix}-{id}")
    }

    fn parse(text: &str) -> Option<Self> {
        let (prefix, id) = text.split_once('-')?;
        let id = Uuid::parse_str(id).ok()?;
        match prefix {
            "ar" => Some(Self::Artist(id)),
            "al" => Some(Self::Album(id)),
            "tr" => Some(Self::Track(id)),
            "pl" => Some(Self::Playlist(id)),
            _ => None,
        }
    }
}

/// How the player signs in.
#[derive(Debug, Eq, PartialEq)]
pub enum Credentials<'a> {
    ApiKey(&'a str),
    Player {
        username: &'a str,
        proof: PlayerProof,
    },
}

#[derive(Debug, Default)]
pub struct Parameters(pub Vec<(String, String)>);

impl Parameters {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.all(name).next()
    }

    pub fn all<'sent>(&'sent self, name: &str) -> impl Iterator<Item = &'sent str> {
        self.0
            .iter()
            .filter(move |(known, _)| known == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn text(&self, name: &str) -> Result<&str, Failure> {
        self.get(name).ok_or_else(|| Failure::missing(name))
    }

    pub fn number(&self, name: &str, default: u32) -> Result<u32, Failure> {
        self.get(name).map_or(Ok(default), |value| {
            value.parse().map_err(|_| Failure::missing(name))
        })
    }

    pub fn item(&self, name: &str) -> Result<Item, Failure> {
        // An id this server never gave out names nothing it has.
        Item::parse(self.text(name)?).ok_or_else(Failure::not_found)
    }

    pub fn artist(&self, name: &str) -> Result<Uuid, Failure> {
        match self.item(name)? {
            Item::Artist(id) => Ok(id),
            _ => Err(Failure::not_found()),
        }
    }

    pub fn album(&self, name: &str) -> Result<Uuid, Failure> {
        match self.item(name)? {
            Item::Album(id) => Ok(id),
            _ => Err(Failure::not_found()),
        }
    }

    pub fn track(&self, name: &str) -> Result<Uuid, Failure> {
        match self.item(name)? {
            Item::Track(id) => Ok(id),
            _ => Err(Failure::not_found()),
        }
    }

    pub fn playlist(&self, name: &str) -> Result<Uuid, Failure> {
        match self.item(name)? {
            Item::Playlist(id) => Ok(id),
            _ => Err(Failure::not_found()),
        }
    }

    pub fn tracks(&self, name: &str) -> Result<Vec<Uuid>, Failure> {
        self.all(name)
            .map(|text| match Item::parse(text) {
                Some(Item::Track(id)) => Ok(id),
                _ => Err(Failure::not_found()),
            })
            .collect()
    }

    pub fn format(&self) -> Format {
        match self.get("f") {
            Some("json") => Format::Json,
            _ => Format::Xml,
        }
    }

    pub fn credentials(&self) -> Result<Credentials<'_>, Failure> {
        let player = ["u", "p", "t", "s"]
            .iter()
            .any(|name| self.get(name).is_some());
        match self.get("apiKey") {
            Some(_) if player => {
                return Err(Failure::new(43, "Send an API key or a password, not both."));
            }
            Some(key) => return Ok(Credentials::ApiKey(key)),
            None => {}
        }
        let username = self.text("u")?;
        let proof = match (self.get("t"), self.get("s"), self.get("p")) {
            (Some(token), Some(salt), _) => PlayerProof::Token {
                token: token.to_owned(),
                salt: salt.to_owned(),
            },
            (_, _, Some(password)) => PlayerProof::Password(plain(password)),
            _ => return Err(Failure::missing("t")),
        };
        Ok(Credentials::Player { username, proof })
    }
}

/// Reads `enc:` followed by hexadecimal bytes, which some players send to hide the password from
/// a passing look.
fn plain(password: &str) -> String {
    let decoded = password.strip_prefix("enc:").and_then(|digits| {
        let bytes: Option<Vec<u8>> = digits
            .as_bytes()
            .chunks(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
            .collect();
        String::from_utf8(bytes?).ok()
    });
    decoded.unwrap_or_else(|| password.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parameters(pairs: &[(&str, &str)]) -> Parameters {
        let own = |(name, value): &(&str, &str)| ((*name).to_owned(), (*value).to_owned());
        Parameters(pairs.iter().map(own).collect())
    }

    #[test]
    fn reads_every_kind_of_sign_in() {
        let sent = parameters(&[("u", "alice"), ("t", "abc"), ("s", "salt")]);
        let token = PlayerProof::Token {
            token: "abc".to_owned(),
            salt: "salt".to_owned(),
        };
        let username = "alice";
        assert_eq!(
            sent.credentials(),
            Ok(Credentials::Player {
                username,
                proof: token
            })
        );
        for password in ["sesame", "enc:736573616d65"] {
            let sent = parameters(&[("u", "alice"), ("p", password)]);
            let proof = PlayerProof::Password("sesame".to_owned());
            assert_eq!(
                sent.credentials(),
                Ok(Credentials::Player { username, proof })
            );
        }
        let sent = parameters(&[("apiKey", "key")]);
        assert_eq!(sent.credentials(), Ok(Credentials::ApiKey("key")));
        assert!(parameters(&[("u", "alice")]).credentials().is_err());
        let both = parameters(&[("u", "alice"), ("apiKey", "key")]);
        assert!(both.credentials().is_err());
    }

    #[test]
    fn ids_carry_their_kind() {
        let id = Uuid::from_u128(7);
        for item in [
            Item::Artist(id),
            Item::Album(id),
            Item::Track(id),
            Item::Playlist(id),
        ] {
            assert_eq!(Item::parse(&item.text()), Some(item));
        }
        assert_eq!(Item::parse("1"), None);
        assert_eq!(Item::parse("xx-1"), None);
    }
}
