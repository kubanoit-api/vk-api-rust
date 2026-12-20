use serde::Deserialize;
use serde_json::Value;
use std::fmt;
use std::time::Duration;
use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

pub const FLOOD_ERROR: i64 = 6;
pub const CAPTCHA_NEEDED: i64 = 14;

pub(crate) const FLOOD_RETRY_WAIT: Duration = Duration::from_millis(500);

#[derive(Debug, Error)]
pub enum Error {
    #[error("transport: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("vk: {0}")]
    Vk(#[from] VkError),
    #[error("http {status}: {body}")]
    Http { status: u16, body: String },
    #[error("decode: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("invalid url: {0}")]
    InvalidUrl(String),
    #[error("invalid method name: {0}")]
    InvalidMethod(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

impl Error {
    pub fn vk_error(&self) -> Option<&VkError> {
        match self {
            Error::Vk(error) => Some(error),
            _ => None,
        }
    }

    pub fn vk_code(&self) -> Option<i64> {
        self.vk_error().map(|error| error.code)
    }

    pub fn is_vk(&self, code: i64) -> bool {
        self.vk_code() == Some(code)
    }

    pub fn is_flood(&self) -> bool {
        self.is_vk(FLOOD_ERROR)
    }

    pub fn is_captcha(&self) -> bool {
        self.is_vk(CAPTCHA_NEEDED)
    }

    pub fn is_auth_failed(&self) -> bool {
        self.is_vk(5)
    }

    pub fn is_access_denied(&self) -> bool {
        matches!(self.vk_code(), Some(7) | Some(15) | Some(203))
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct VkError {
    #[serde(default, rename = "error_code")]
    pub code: i64,
    #[serde(default, rename = "error_msg")]
    pub message: String,
    #[serde(flatten)]
    pub raw: Value,
}

impl VkError {
    pub fn parse(value: &Value) -> Option<Self> {
        serde_json::from_value(value.clone()).ok()
    }

    pub fn new(code: i64, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            raw: Value::Object(serde_json::Map::new()),
        }
    }

    pub fn field(&self, name: &str) -> Option<&Value> {
        self.raw.get(name)
    }

    pub fn request_params(&self) -> Option<&Vec<Value>> {
        self.field("request_params")?.as_array()
    }

    pub fn captcha_sid(&self) -> Option<i64> {
        self.field("captcha_sid")?.as_i64()
    }

    pub fn captcha_img(&self) -> Option<&str> {
        self.field("captcha_img")?.as_str()
    }

    pub fn redirect_uri(&self) -> Option<&str> {
        self.field("redirect_uri")?.as_str()
    }

    pub fn execute_errors(&self) -> Option<&Vec<Value>> {
        self.field("execute_errors")?.as_array()
    }

    pub fn is(&self, code: i64) -> bool {
        self.code == code
    }

    pub fn is_flood(&self) -> bool {
        self.is(FLOOD_ERROR)
    }

    pub fn is_captcha(&self) -> bool {
        self.is(CAPTCHA_NEEDED)
    }

    pub fn is_auth_failed(&self) -> bool {
        self.is(5)
    }

    pub fn is_access_denied(&self) -> bool {
        matches!(self.code, 7 | 15 | 203)
    }
}

impl fmt::Display for VkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.code, self.message)
    }
}

impl std::error::Error for VkError {}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_error_and_keeps_extras() {
        let error = VkError::parse(&json!({
            "error_code": 14,
            "error_msg": "Captcha needed",
            "captcha_sid": 12345,
            "captcha_img": "https://api.vk.ru/captcha.php?sid=12345",
            "request_params": [{"key": "v", "value": "5.199"}]
        }))
        .unwrap();
        assert_eq!(error.code, 14);
        assert_eq!(error.message, "Captcha needed");
        assert!(error.is_captcha());
        assert_eq!(error.captcha_sid(), Some(12345));
        assert_eq!(
            error.captcha_img(),
            Some("https://api.vk.ru/captcha.php?sid=12345")
        );
        assert_eq!(error.request_params().unwrap()[0]["key"], "v");
    }

    #[test]
    fn tolerates_missing_fields() {
        let error = VkError::parse(&json!({"error_code": 1})).unwrap();
        assert_eq!(error.code, 1);
        assert_eq!(error.message, "");
        assert!(error.request_params().is_none());
        assert!(!error.is_access_denied());
    }
}
