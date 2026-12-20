use super::{Client, wrap_request};
use crate::error::Result;
use crate::models::{Feed, LikesCount, User};
use crate::params::Param;
use serde_json::Value;

pub struct Likes<'a> {
    client: &'a Client,
}

wrap_request!(LikesList);

impl<'a> Likes<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn add(
        &self,
        type_: impl Into<String>,
        owner_id: impl Param,
        item_id: impl Param,
    ) -> Result<LikesCount> {
        self.client
            .request("likes.add")
            .param("type", type_.into())
            .param("owner_id", owner_id)
            .param("item_id", item_id)
            .send_as()
            .await
    }

    pub async fn add_from_group(
        &self,
        type_: impl Into<String>,
        owner_id: impl Param,
        item_id: impl Param,
        from_group: bool,
    ) -> Result<LikesCount> {
        self.client
            .request("likes.add")
            .param("type", type_.into())
            .param("owner_id", owner_id)
            .param("item_id", item_id)
            .param("from_group", from_group)
            .send_as()
            .await
    }

    pub async fn delete(
        &self,
        type_: impl Into<String>,
        owner_id: impl Param,
        item_id: impl Param,
    ) -> Result<LikesCount> {
        self.client
            .request("likes.delete")
            .param("type", type_.into())
            .param("owner_id", owner_id)
            .param("item_id", item_id)
            .send_as()
            .await
    }

    pub fn list(
        &self,
        type_: impl Into<String>,
        owner_id: impl Param,
        item_id: impl Param,
    ) -> LikesList<'a> {
        LikesList::new(self.client, "likes.getList")
            .param("type", type_.into())
            .param("owner_id", owner_id)
            .param("item_id", item_id)
    }

    pub async fn is_liked(
        &self,
        user_id: impl Param,
        type_: impl Into<String>,
        owner_id: impl Param,
        item_id: impl Param,
    ) -> Result<bool> {
        let value = self
            .client
            .request("likes.isLiked")
            .param("user_id", user_id)
            .param("type", type_.into())
            .param("owner_id", owner_id)
            .param("item_id", item_id)
            .send()
            .await?;
        Ok(value.get("liked").and_then(Value::as_i64).unwrap_or(0) == 1)
    }
}

impl<'a> LikesList<'a> {
    pub fn filter(self, filter: impl Param) -> Self {
        self.param("filter", filter)
    }

    pub fn friends_only(self, enabled: bool) -> Self {
        self.param("friends_only", enabled)
    }

    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }

    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn skip_own(self, enabled: bool) -> Self {
        self.param("skip_own", enabled)
    }

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub async fn send_users(self) -> Result<Feed<User>> {
        self.0.send_as().await
    }
}
