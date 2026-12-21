//! Answers of the Subsonic protocol. One tree is written as XML or as JSON.

use std::error::Error as _;
use std::fmt::Write;

use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use homebeats_core::DomainError;
use serde_json::{Map, Value};

const PROTOCOL_VERSION: &str = "1.16.1";
const NAMESPACE: &str = "http://subsonic.org/restapi";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Format {
    #[default]
    Xml,
    Json,
}

enum Field {
    /// An attribute in XML.
    Value(Value),
    /// The text inside the XML element.
    Text(String),
    One(Element),
    /// Repeated XML elements. JSON keeps an empty list, which players rely on.
    Many(Vec<Element>),
}

/// An XML element or JSON object with its fields in order.
#[derive(Default)]
pub struct Element(Vec<(&'static str, Field)>);

impl Element {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn set(mut self, name: &'static str, value: impl Into<Value>) -> Self {
        self.0.push((name, Field::Value(value.into())));
        self
    }

    /// Leaves the field out without a value.
    #[must_use]
    pub fn maybe(self, name: &'static str, value: Option<impl Into<Value>>) -> Self {
        match value {
            Some(value) => self.set(name, value),
            None => self,
        }
    }

    /// The element's text, called `value` in JSON.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.0.push(("value", Field::Text(text.into())));
        self
    }

    #[must_use]
    pub fn one(mut self, name: &'static str, element: Self) -> Self {
        self.0.push((name, Field::One(element)));
        self
    }

    #[must_use]
    pub fn many(mut self, name: &'static str, elements: impl IntoIterator<Item = Self>) -> Self {
        self.0
            .push((name, Field::Many(elements.into_iter().collect())));
        self
    }

    fn json(self) -> Value {
        let fields = self.0.into_iter().map(|(name, field)| {
            let value = match field {
                Field::Value(value) => value,
                Field::Text(text) => Value::from(text),
                Field::One(element) => element.json(),
                Field::Many(elements) => elements.into_iter().map(Self::json).collect(),
            };
            (name.to_owned(), value)
        });
        Value::Object(fields.collect::<Map<_, _>>())
    }

    fn xml(&self, name: &str, output: &mut String) {
        output.push('<');
        output.push_str(name);
        for (name, field) in &self.0 {
            if let Field::Value(value) = field {
                // Writing to a string cannot fail.
                let _ = match value {
                    Value::String(text) => write!(output, " {name}=\"{}\"", escape(text)),
                    other => write!(output, " {name}=\"{other}\""),
                };
            }
        }
        output.push('>');
        for (name, field) in &self.0 {
            match field {
                Field::Value(_) => {}
                Field::Text(text) => output.push_str(&escape(text)),
                Field::One(element) => element.xml(name, output),
                Field::Many(elements) => {
                    for element in elements {
                        element.xml(name, output);
                    }
                }
            }
        }
        output.push_str("</");
        output.push_str(name);
        output.push('>');
    }
}

/// Escapes text for XML, and drops the control characters it cannot carry at all.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\n' => escaped.push_str("&#10;"),
            '\u{fffe}' | '\u{ffff}' => {}
            letter if letter.is_control() && letter != '\t' => {}
            letter => escaped.push(letter),
        }
    }
    escaped
}

/// A failure as the protocol numbers them.
#[derive(Debug, Eq, PartialEq)]
pub struct Failure {
    code: u16,
    message: String,
}

impl Failure {
    pub fn new(code: u16, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn missing(parameter: &str) -> Self {
        Self::new(
            10,
            format!("The parameter {parameter} is missing or wrong."),
        )
    }

    pub fn not_found() -> Self {
        Self::new(70, "Not found.")
    }
}

impl From<DomainError> for Failure {
    fn from(error: DomainError) -> Self {
        let code = match &error {
            DomainError::EntityNotFound { .. } => 70,
            DomainError::Forbidden { .. } => 50,
            DomainError::Internal { .. } => {
                let source = error.source().map(ToString::to_string);
                tracing::error!(error = %error, source, "api.subsonic.failed");
                return Self::new(0, "An unexpected error occurred.");
            }
            _ => 0,
        };
        Self::new(code, error.to_string())
    }
}

/// The whole answer. The protocol reports failures with status 200.
pub fn respond(format: Format, result: Result<Element, Failure>) -> Response {
    let (status, content) = match result {
        Ok(content) => ("ok", content),
        Err(failure) => {
            let error = Element::new()
                .set("code", failure.code)
                .set("message", failure.message);
            ("failed", Element::new().one("error", error))
        }
    };
    let mut root = Element::new();
    if format == Format::Xml {
        root = root.set("xmlns", NAMESPACE);
    }
    root = root
        .set("status", status)
        .set("version", PROTOCOL_VERSION)
        .set("type", "homebeats")
        .set("serverVersion", env!("CARGO_PKG_VERSION"))
        .set("openSubsonic", true);
    root.0.extend(content.0);
    let (kind, body) = match format {
        Format::Json => {
            let body = Element::new().one("subsonic-response", root).json();
            ("application/json", body.to_string())
        }
        Format::Xml => {
            let mut body = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>".to_owned();
            root.xml("subsonic-response", &mut body);
            ("application/xml", body)
        }
    };
    ([(CONTENT_TYPE, kind), (CACHE_CONTROL, "no-store")], body).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Element {
        Element::new().one(
            "list",
            Element::new()
                .set("name", "R&B \"<1>\"\u{1}")
                .maybe("year", None::<u16>)
                .many(
                    "line",
                    [Element::new().set("start", 5).text("a < b"), Element::new()],
                )
                .many("none", []),
        )
    }

    #[test]
    fn writes_xml() {
        let mut xml = String::new();
        sample().xml("root", &mut xml);
        assert_eq!(
            xml,
            "<root><list name=\"R&amp;B &quot;&lt;1&gt;&quot;\">\
             <line start=\"5\">a &lt; b</line><line></line></list></root>"
        );
    }

    #[test]
    fn writes_json() {
        let expected = serde_json::json!({"list": {
            "name": "R&B \"<1>\"\u{1}",
            "line": [{"start": 5, "value": "a < b"}, {}],
            "none": []
        }});
        assert_eq!(sample().json(), expected);
    }
}
