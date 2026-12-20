mod groups;
mod likes;
mod messages;
mod photos;
mod request;
mod stats;
mod users;
mod wall;

use crate::error::{Error, FLOOD_RETRY_WAIT, Result, VkError};
use crate::params::{Params, to_json};
use reqwest::StatusCode;
use reqwest::header::ACCEPT;
use reqwest::multipart::{Form, Part};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::time::Duration;
use tokio::time::sleep;

pub use groups::Groups;
pub use likes::Likes;
pub use messages::Messages;
pub use photos::Photos;
pub use request::RawParam;
pub use request::Request;
pub(crate) use request::wrap_request;
pub use stats::Stats;
pub use users::Users;
pub use wall::Wall;

pub const DEFAULT_BASE_URL: &str = "https://api.vk.ru";
pub const DEFAULT_API_VERSION: &str = "5.199";
pub const EXECUTE_LIMIT: usize = 25;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const DEFAULT_FLOOD_RETRIES: u32 = 2;

#[derive(Clone, Debug)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
    token: Option<String>,
    version: String,
    flood_retries: u32,
}

impl Client {
    pub fn new(token: impl Into<String>) -> Result<Self> {
        Self::build(Some(token.into()))
    }

    pub fn anonymous() -> Result<Self> {
        Self::build(None)
    }

    fn build(token: Option<String>) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(Error::Transport)?;
        Ok(Self {
            http,
            base_url: DEFAULT_BASE_URL.to_string(),
            token: token.filter(|token| !token.is_empty()),
            version: DEFAULT_API_VERSION.to_string(),
            flood_retries: DEFAULT_FLOOD_RETRIES,
        })
    }

    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }

    pub fn with_api_version(mut self, version: impl Into<String>) -> Self {
        self.version = version.into();
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Result<Self> {
        self.http = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(Error::Transport)?;
        Ok(self)
    }

    pub fn with_flood_retries(mut self, retries: u32) -> Self {
        self.flood_retries = retries;
        self
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn api_version(&self) -> &str {
        &self.version
    }

    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    pub async fn call(&self, method: &str, params: &Params) -> Result<Value> {
        self.send(method, params).await
    }

    pub async fn call_as<T: DeserializeOwned>(&self, method: &str, params: &Params) -> Result<T> {
        let value = self.send(method, params).await?;
        Ok(serde_json::from_value(value)?)
    }

    pub fn request(&self, method: &'static str) -> Request<'_> {
        Request::new(self, method)
    }

    pub async fn execute(&self, calls: &[(&str, &Params)]) -> Result<Vec<Value>> {
        if calls.len() > EXECUTE_LIMIT {
            return Err(Error::InvalidMethod(format!(
                "execute accepts at most {EXECUTE_LIMIT} calls, got {}",
                calls.len()
            )));
        }
        if calls.is_empty() {
            return Ok(Vec::new());
        }
        let mut code = String::new();
        for (index, (method, params)) in calls.iter().enumerate() {
            validate_method(method)?;
            code.push_str(&format!(
                "var r{index} = API.{method}({}); ",
                to_json(params)
            ));
        }
        let names = (0..calls.len())
            .map(|index| format!("r{index}"))
            .collect::<Vec<_>>()
            .join(",");
        code.push_str(&format!("return [{names}];"));
        let value = self
            .send("execute", &Params::new().raw("code", code))
            .await?;
        value
            .as_array()
            .cloned()
            .ok_or_else(|| Error::InvalidMethod("execute returned no array".to_string()))
    }

    pub async fn upload(&self, upload: UploadBytes<'_>) -> Result<Value> {
        let url = parse_url(upload.url)?;
        let mut part = Part::bytes(upload.bytes.to_vec()).file_name(upload.file_name.to_string());
        if let Some(mime) = upload.mime {
            part = part
                .mime_str(mime)
                .map_err(|_| Error::InvalidUrl(format!("invalid mime type {mime}")))?;
        }
        let response = self
            .http
            .post(url)
            .multipart(Form::new().part(upload.field.to_string(), part))
            .send()
            .await?;
        let status = response.status();
        let body = response.bytes().await?.to_vec();
        match parse_body(&body) {
            Some(value) => Ok(value),
            None => Err(http_error(status, &body)),
        }
    }

    pub fn groups(&self) -> Groups<'_> {
        Groups::new(self)
    }

    pub fn wall(&self) -> Wall<'_> {
        Wall::new(self)
    }

    pub fn messages(&self) -> Messages<'_> {
        Messages::new(self)
    }

    pub fn photos(&self) -> Photos<'_> {
        Photos::new(self)
    }

    pub fn stats(&self) -> Stats<'_> {
        Stats::new(self)
    }

    pub fn users(&self) -> Users<'_> {
        Users::new(self)
    }

    pub fn likes(&self) -> Likes<'_> {
        Likes::new(self)
    }

    pub(crate) async fn send(&self, method: &str, params: &Params) -> Result<Value> {
        validate_method(method)?;
        let url = parse_url(&format!("{}/method/{method}", self.base_url))?;
        let mut form: Vec<(String, String)> = vec![("v".to_string(), self.version.clone())];
        if let Some(token) = &self.token {
            form.push(("access_token".to_string(), token.clone()));
        }
        form.extend(params.pairs().iter().cloned());

        let mut attempt = 0;
        loop {
            let response = self
                .http
                .post(url.clone())
                .header(ACCEPT, "application/json")
                .form(&form)
                .send()
                .await?;
            let status = response.status();
            let body = response.bytes().await?.to_vec();
            let value = match parse_body(&body) {
                Some(value) => value,
                None => return Err(http_error(status, &body)),
            };
            if let Some(error) = value.get("error") {
                let error = VkError::parse(error)
                    .ok_or_else(|| Error::InvalidMethod("malformed vk error".to_string()))?;
                if (error.is_flood() || status == StatusCode::TOO_MANY_REQUESTS)
                    && attempt < self.flood_retries
                {
                    sleep(FLOOD_RETRY_WAIT * (attempt + 1)).await;
                    attempt += 1;
                    continue;
                }
                return Err(Error::Vk(error));
            }
            return value
                .get("response")
                .cloned()
                .ok_or_else(|| Error::InvalidMethod("no response field".to_string()));
        }
    }
}

#[derive(Clone, Debug)]
pub struct UploadBytes<'a> {
    pub url: &'a str,
    pub field: &'a str,
    pub file_name: &'a str,
    pub bytes: &'a [u8],
    pub mime: Option<&'a str>,
}

impl<'a> UploadBytes<'a> {
    pub fn new(url: &'a str, field: &'a str, file_name: &'a str, bytes: &'a [u8]) -> Self {
        Self {
            url,
            field,
            file_name,
            bytes,
            mime: None,
        }
    }

    pub fn with_mime(mut self, mime: Option<&'a str>) -> Self {
        self.mime = mime;
        self
    }
}

fn validate_method(method: &str) -> Result<()> {
    let valid = method.split('.').all(|part| {
        !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    });
    if valid {
        return Ok(());
    }
    Err(Error::InvalidMethod(method.to_string()))
}

fn parse_url(url: &str) -> Result<reqwest::Url> {
    reqwest::Url::parse(url).map_err(|_| Error::InvalidUrl(url.to_string()))
}

fn parse_body(body: &[u8]) -> Option<Value> {
    serde_json::from_slice(body).ok()
}

fn http_error(status: StatusCode, body: &[u8]) -> Error {
    let text = String::from_utf8_lossy(body);
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let excerpt: String = if collapsed.starts_with('<') {
        "non-JSON response".to_string()
    } else {
        collapsed.chars().take(200).collect()
    };
    Error::Http {
        status: status.as_u16(),
        body: excerpt,
    }
}
