use crate::client::Client;
use crate::error::{Error, Result};
use crate::params::{Param, Params};
use serde::de::DeserializeOwned;
use serde_json::Value;

pub struct Request<'a> {
    pub(crate) client: &'a Client,
    pub(crate) method: &'static str,
    pub(crate) params: Params,
}

impl<'a> Request<'a> {
    pub(crate) fn new(client: &'a Client, method: &'static str) -> Self {
        Self {
            client,
            method,
            params: Params::new(),
        }
    }

    pub fn param(mut self, key: impl Into<String>, value: impl Param) -> Self {
        self.params = self.params.add(key, value);
        self
    }

    pub fn param_opt(mut self, key: impl Into<String>, value: Option<impl Param>) -> Self {
        self.params = self.params.opt(key, value);
        self
    }

    pub fn param_list<I>(mut self, key: impl Into<String>, values: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.params = self.params.list(key, values);
        self
    }

    pub fn raw(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.params = self.params.raw(key, value);
        self
    }

    pub fn method(&self) -> &str {
        self.method
    }

    pub fn params(&self) -> &Params {
        &self.params
    }

    pub async fn send(self) -> Result<Value> {
        self.client.call(self.method, &self.params).await
    }

    pub(crate) async fn send_as<T: DeserializeOwned>(self) -> Result<T> {
        self.client.call_as(self.method, &self.params).await
    }

    pub async fn send_ok(self) -> Result<bool> {
        let value = self.send().await?;
        Ok(is_ok(&value))
    }

    pub(crate) fn upload_fields(mut self, upload: &Value) -> Result<Self> {
        let photo = upload
            .get("photo")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidMethod("upload result has no photo".to_string()))?;
        let hash = upload
            .get("hash")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::InvalidMethod("upload result has no hash".to_string()))?;
        self.params = self.params.add("photo", photo).add("hash", hash);
        if let Some(server) = upload.get("server") {
            let server = match server {
                Value::String(server) => server.trim_matches('"').to_string(),
                other => other.to_string(),
            };
            self.params = self.params.raw("server", server);
        }
        Ok(self)
    }
}

pub trait RawParam {
    fn raw_param(self, key: String, value: String) -> Self;
}

impl<'a> RawParam for Request<'a> {
    fn raw_param(mut self, key: String, value: String) -> Self {
        self.params = self.params.raw(key, value);
        self
    }
}

macro_rules! wrap_request {
    ($name:ident) => {
        pub struct $name<'a>(pub(crate) crate::client::Request<'a>);

        impl<'a> crate::client::RawParam for $name<'a> {
            fn raw_param(mut self, key: String, value: String) -> Self {
                self.0 = self.0.raw_param(key, value);
                self
            }
        }

        impl<'a> $name<'a> {
            pub(crate) fn new(client: &'a crate::client::Client, method: &'static str) -> Self {
                Self(crate::client::Request::new(client, method))
            }

            pub(crate) fn map(
                self,
                f: impl FnOnce(crate::client::Request<'a>) -> crate::client::Request<'a>,
            ) -> Self {
                Self(f(self.0))
            }

            pub fn param(
                mut self,
                key: impl Into<String>,
                value: impl crate::params::Param,
            ) -> Self {
                self.0 = self.0.param(key, value);
                self
            }

            pub fn param_opt(
                self,
                key: impl Into<String>,
                value: Option<impl crate::params::Param>,
            ) -> Self {
                self.map(|request| request.param_opt(key, value))
            }

            pub fn param_list<I>(self, key: impl Into<String>, values: I) -> Self
            where
                I: IntoIterator,
                I::Item: crate::params::Param,
            {
                self.map(|request| request.param_list(key, values))
            }

            pub fn raw(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
                self.0 = self.0.raw(key, value);
                self
            }

            pub fn params(&self) -> &crate::params::Params {
                self.0.params()
            }

            pub async fn send(self) -> crate::error::Result<serde_json::Value> {
                self.0.send().await
            }

            pub async fn send_ok(self) -> crate::error::Result<bool> {
                self.0.send_ok().await
            }
        }
    };
}

pub(crate) use wrap_request;

pub(crate) fn is_ok(value: &Value) -> bool {
    value.as_i64() == Some(1) || value.as_bool() == Some(true)
}
