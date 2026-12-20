use super::{Client, wrap_request};
use crate::error::Result;
use crate::models::{Feed, User};
use crate::params::Param;
use serde_json::Value;

pub struct Users<'a> {
    client: &'a Client,
}

wrap_request!(UsersGet);
wrap_request!(Followers);

impl<'a> Users<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub fn get<I>(&self, user_ids: I) -> UsersGet<'a>
    where
        I: IntoIterator,
        I::Item: Param,
    {
        UsersGet::new(self.client, "users.get").param_list("user_ids", user_ids)
    }

    pub fn me(&self) -> UsersGet<'a> {
        UsersGet::new(self.client, "users.get")
    }

    pub fn followers(&self, user_id: impl Param) -> Followers<'a> {
        Followers::new(self.client, "users.getFollowers").param("user_id", user_id)
    }

    pub async fn resolve_screen_name(&self, screen_name: impl Into<String>) -> Result<Value> {
        self.client
            .request("utils.resolveScreenName")
            .param("screen_name", screen_name.into())
            .send()
            .await
    }
}

impl<'a> UsersGet<'a> {
    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub fn name_case(self, name_case: impl Param) -> Self {
        self.param("name_case", name_case)
    }

    pub fn on_behalf_of_group(self, group_id: impl Param) -> Self {
        self.param("from_group_id", group_id)
    }

    pub async fn send_users(self) -> Result<Vec<User>> {
        self.0.send_as().await
    }
}

impl<'a> Followers<'a> {
    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn name_case(self, name_case: impl Param) -> Self {
        self.param("name_case", name_case)
    }

    pub async fn send_feed(self) -> Result<Feed<User>> {
        self.0.send_as().await
    }
}
