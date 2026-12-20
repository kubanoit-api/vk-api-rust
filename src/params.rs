use std::borrow::Cow;

pub trait Param {
    fn param(self) -> String;
}

impl Param for &str {
    fn param(self) -> String {
        self.to_string()
    }
}

impl Param for String {
    fn param(self) -> String {
        self
    }
}

impl Param for &String {
    fn param(self) -> String {
        self.clone()
    }
}

impl Param for Cow<'_, str> {
    fn param(self) -> String {
        self.into_owned()
    }
}

macro_rules! impl_param_display {
    ($($ty:ty),* $(,)?) => {
        $(impl Param for $ty {
            fn param(self) -> String {
                self.to_string()
            }
        })*
    };
}

impl_param_display!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

impl Param for bool {
    fn param(self) -> String {
        if self { "1" } else { "0" }.to_string()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Params(Vec<(String, String)>);

impl Params {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    pub fn add(mut self, key: impl Into<String>, value: impl Param) -> Self {
        self.0.push((key.into(), value.param()));
        self
    }

    pub fn opt(self, key: impl Into<String>, value: Option<impl Param>) -> Self {
        match value {
            Some(value) => self.add(key, value),
            None => self,
        }
    }

    pub fn list<I>(mut self, key: impl Into<String>, values: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        let joined = join(values);
        if !joined.is_empty() {
            self.0.push((key.into(), joined));
        }
        self
    }

    pub fn raw(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.0.push((key.into(), value.into()));
        self
    }

    pub fn raw_opt(self, key: impl Into<String>, value: Option<impl Into<String>>) -> Self {
        match value {
            Some(value) => self.raw(key, value),
            None => self,
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .rev()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }

    pub(crate) fn pairs(&self) -> &[(String, String)] {
        &self.0
    }
}

impl<K, V> FromIterator<(K, V)> for Params
where
    K: Into<String>,
    V: Param,
{
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        iter.into_iter()
            .fold(Self::new(), |params, (key, value)| params.add(key, value))
    }
}

pub(crate) fn join<I>(values: I) -> String
where
    I: IntoIterator,
    I::Item: Param,
{
    values
        .into_iter()
        .map(Param::param)
        .collect::<Vec<_>>()
        .join(",")
}

pub(crate) fn to_json(params: &Params) -> serde_json::Value {
    let mut object = serde_json::Map::new();
    for (key, value) in params.iter() {
        object.insert(
            key.to_string(),
            serde_json::Value::String(value.to_string()),
        );
    }
    serde_json::Value::Object(object)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_values() {
        let params = Params::new()
            .add("s", "x y")
            .add("i", 7i64)
            .add("b", true)
            .add("f", 1.5f64);
        assert_eq!(params.get("s"), Some("x y"));
        assert_eq!(params.get("i"), Some("7"));
        assert_eq!(params.get("b"), Some("1"));
        assert_eq!(params.get("f"), Some("1.5"));
    }

    #[test]
    fn lists_and_options() {
        let params = Params::new()
            .list("ids", [1, 2, 3])
            .list("empty", Vec::<u8>::new())
            .opt("o", Some("y"))
            .opt("n", None::<u8>);
        assert_eq!(params.get("ids"), Some("1,2,3"));
        assert_eq!(params.get("empty"), None);
        assert_eq!(params.get("o"), Some("y"));
        assert_eq!(params.get("n"), None);
        assert_eq!(params.len(), 2);
    }

    #[test]
    fn json_object_keeps_strings() {
        let value = to_json(&Params::new().list("user_ids", [1, 2]).add("fields", "sex"));
        assert_eq!(value.to_string(), r#"{"fields":"sex","user_ids":"1,2"}"#);
    }
}
