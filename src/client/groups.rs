use super::{Client, Request, wrap_request};
use crate::error::Result;
use crate::models::{Feed, Group, GroupsResponse, Member, OnlineStatus, TokenPermissions, User};
use crate::params::Param;
use serde_json::Value;

pub struct Groups<'a> {
    client: &'a Client,
}

wrap_request!(GroupsGetById);
wrap_request!(GroupsGet);
wrap_request!(GroupsMembers);
wrap_request!(GroupsRequests);
wrap_request!(GroupsBanned);
wrap_request!(GroupsEdit);
wrap_request!(GroupsEditManager);
wrap_request!(GroupsSetSettings);
wrap_request!(GroupsBan);
wrap_request!(GroupsInvite);
wrap_request!(GroupsIsMember);
wrap_request!(GroupsCallbackServers);

impl<'a> Groups<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub fn get_by_id<I>(&self, group_ids: I) -> GroupsGetById<'a>
    where
        I: IntoIterator,
        I::Item: Param,
    {
        GroupsGetById::new(self.client, "groups.getById")
            .map(|request| request.param_list("group_ids", group_ids))
    }

    pub fn get(&self) -> GroupsGet<'a> {
        GroupsGet::new(self.client, "groups.get")
    }

    pub fn members(&self, group_id: impl Param) -> GroupsMembers<'a> {
        GroupsMembers::new(self.client, "groups.getMembers")
            .map(|request| request.param("group_id", group_id))
    }

    pub fn managers(&self, group_id: impl Param) -> GroupsMembers<'a> {
        self.members(group_id).filter("managers")
    }

    pub fn requests(&self, group_id: impl Param) -> GroupsRequests<'a> {
        GroupsRequests::new(self.client, "groups.getRequests")
            .map(|request| request.param("group_id", group_id))
    }

    pub fn banned(&self, group_id: impl Param) -> GroupsBanned<'a> {
        GroupsBanned::new(self.client, "groups.getBanned")
            .map(|request| request.param("group_id", group_id))
    }

    pub async fn settings(&self, group_id: impl Param) -> Result<Value> {
        Request::new(self.client, "groups.getSettings")
            .param("group_id", group_id)
            .send()
            .await
    }

    pub fn edit(&self, group_id: impl Param) -> GroupsEdit<'a> {
        GroupsEdit::new(self.client, "groups.edit")
            .map(|request| request.param("group_id", group_id))
    }

    pub fn edit_manager(&self, group_id: impl Param, user_id: impl Param) -> GroupsEditManager<'a> {
        GroupsEditManager::new(self.client, "groups.editManager").map(|request| {
            request
                .param("group_id", group_id)
                .param("user_id", user_id)
        })
    }

    pub fn set_settings(&self, group_id: impl Param) -> GroupsSetSettings<'a> {
        GroupsSetSettings::new(self.client, "groups.setSettings")
            .map(|request| request.param("group_id", group_id))
    }

    pub async fn online_status(&self, group_id: impl Param) -> Result<OnlineStatus> {
        Request::new(self.client, "groups.getOnlineStatus")
            .param("group_id", group_id)
            .send_as()
            .await
    }

    pub async fn disable_online(&self, group_id: impl Param) -> Result<bool> {
        Request::new(self.client, "groups.disableOnline")
            .param("group_id", group_id)
            .send_as::<Value>()
            .await
            .map(|value| super::request::is_ok(&value))
    }

    pub async fn token_permissions(&self) -> Result<TokenPermissions> {
        Request::new(self.client, "groups.getTokenPermissions")
            .send_as()
            .await
    }

    pub fn ban(&self, group_id: impl Param, owner_id: impl Param) -> GroupsBan<'a> {
        GroupsBan::new(self.client, "groups.ban").map(|request| {
            request
                .param("group_id", group_id)
                .param("owner_id", owner_id)
        })
    }

    pub async fn unban(&self, group_id: impl Param, owner_id: impl Param) -> Result<bool> {
        Request::new(self.client, "groups.unban")
            .param("group_id", group_id)
            .param("owner_id", owner_id)
            .send_as::<Value>()
            .await
            .map(|value| super::request::is_ok(&value))
    }

    pub fn invite(&self, group_id: impl Param, user_id: impl Param) -> GroupsInvite<'a> {
        GroupsInvite::new(self.client, "groups.invite").map(|request| {
            request
                .param("group_id", group_id)
                .param("user_id", user_id)
        })
    }

    pub fn is_member(&self, group_id: impl Param) -> GroupsIsMember<'a> {
        GroupsIsMember::new(self.client, "groups.isMember")
            .map(|request| request.param("group_id", group_id))
    }

    pub async fn callback_confirmation_code(&self, group_id: impl Param) -> Result<String> {
        let value = Request::new(self.client, "groups.getCallbackConfirmationCode")
            .param("group_id", group_id)
            .send()
            .await?;
        value
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| crate::Error::InvalidMethod("no confirmation code".to_string()))
    }

    pub fn callback_servers(&self, group_id: impl Param) -> GroupsCallbackServers<'a> {
        GroupsCallbackServers::new(self.client, "groups.getCallbackServers")
            .map(|request| request.param("group_id", group_id))
    }
}

impl<'a> GroupsGetById<'a> {
    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub async fn send_groups(self) -> Result<Vec<Group>> {
        Ok(self.0.send_as::<GroupsResponse>().await?.into_groups())
    }
}

impl<'a> GroupsGet<'a> {
    pub fn user_id(self, user_id: impl Param) -> Self {
        self.param("user_id", user_id)
    }

    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }

    pub fn filter<I>(self, filter: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("filter", filter)
    }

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

    pub async fn send_feed(self) -> Result<Feed<Group>> {
        self.0.send_as().await
    }
}

impl<'a> GroupsMembers<'a> {
    pub fn filter(self, filter: impl Param) -> Self {
        self.param("filter", filter)
    }

    pub fn sort(self, sort: impl Param) -> Self {
        self.param("sort", sort)
    }

    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub async fn send_feed(self) -> Result<Feed<Member>> {
        self.0.send_as().await
    }
}

impl<'a> GroupsRequests<'a> {
    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub async fn send_feed(self) -> Result<Feed<User>> {
        self.0.send_as().await
    }
}

impl<'a> GroupsBanned<'a> {
    pub fn owner_id(self, owner_id: impl Param) -> Self {
        self.param("owner_id", owner_id)
    }

    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub async fn send_feed(self) -> Result<Feed<User>> {
        self.0.send_as().await
    }
}

impl<'a> GroupsEdit<'a> {
    pub fn title(self, title: impl Into<String>) -> Self {
        self.param("title", title.into())
    }

    pub fn description(self, description: impl Into<String>) -> Self {
        self.param("description", description.into())
    }

    pub fn screen_name(self, screen_name: impl Into<String>) -> Self {
        self.param("screen_name", screen_name.into())
    }

    pub fn website(self, website: impl Into<String>) -> Self {
        self.param("website", website.into())
    }

    pub fn access(self, access: impl Param) -> Self {
        self.param("access", access)
    }

    pub fn subject(self, subject: impl Param) -> Self {
        self.param("subject", subject)
    }

    pub fn email(self, email: impl Into<String>) -> Self {
        self.param("email", email.into())
    }

    pub fn phone(self, phone: impl Into<String>) -> Self {
        self.param("phone", phone.into())
    }

    pub fn rss(self, rss: impl Into<String>) -> Self {
        self.param("rss", rss.into())
    }

    pub fn age_limits(self, age_limits: impl Param) -> Self {
        self.param("age_limits", age_limits)
    }

    pub fn section(self, key: &'static str, value: impl Param) -> Self {
        self.param(key, value)
    }

    pub fn obscene_filter(self, enabled: bool) -> Self {
        self.param("obscene_filter", enabled)
    }

    pub fn toxic_filter(self, enabled: bool) -> Self {
        self.param("toxic_filter", enabled)
    }

    pub fn disable_replies_from_groups(self, enabled: bool) -> Self {
        self.param("disable_replies_from_groups", enabled)
    }

    pub fn market(self, enabled: impl Param) -> Self {
        self.param("market", enabled)
    }

    pub fn country(self, country: impl Param) -> Self {
        self.param("country", country)
    }

    pub fn city(self, city: impl Param) -> Self {
        self.param("city", city)
    }
}

impl<'a> GroupsEditManager<'a> {
    pub fn role(self, role: impl Param) -> Self {
        self.param("role", role)
    }

    pub fn contact(self, enabled: bool) -> Self {
        self.param("is_contact", enabled)
    }

    pub fn call_operator(self, enabled: bool) -> Self {
        self.param("is_call_operator", enabled)
    }

    pub fn contact_position(self, position: impl Into<String>) -> Self {
        self.param("contact_position", position.into())
    }

    pub fn contact_phone(self, phone: impl Into<String>) -> Self {
        self.param("contact_phone", phone.into())
    }

    pub fn contact_email(self, email: impl Into<String>) -> Self {
        self.param("contact_email", email.into())
    }
}

impl<'a> GroupsSetSettings<'a> {
    pub fn messages(self, enabled: bool) -> Self {
        self.param("messages", enabled)
    }

    pub fn bots_capabilities(self, enabled: bool) -> Self {
        self.param("bots_capabilities", enabled)
    }

    pub fn bots_start_button(self, enabled: bool) -> Self {
        self.param("bots_start_button", enabled)
    }

    pub fn bots_add_to_chat(self, enabled: bool) -> Self {
        self.param("bots_add_to_chat", enabled)
    }

    pub fn bot_online_booking(self, enabled: bool) -> Self {
        self.param("bot_online_booking_enabled", enabled)
    }
}

impl<'a> GroupsBan<'a> {
    pub fn end_date(self, end_date: impl Param) -> Self {
        self.param("end_date", end_date)
    }

    pub fn reason(self, reason: impl Param) -> Self {
        self.param("reason", reason)
    }

    pub fn comment(self, comment: impl Into<String>) -> Self {
        self.param("comment", comment.into())
    }

    pub fn comment_visible(self, visible: bool) -> Self {
        self.param("comment_visible", visible)
    }
}

impl<'a> GroupsInvite<'a> {
    pub fn user_ids<I>(self, user_ids: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("user_ids_list", user_ids)
    }
}

impl<'a> GroupsIsMember<'a> {
    pub fn user_id(self, user_id: impl Param) -> Self {
        self.param("user_id", user_id)
    }

    pub fn user_ids<I>(self, user_ids: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("user_ids", user_ids)
    }

    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }
}

impl<'a> GroupsCallbackServers<'a> {
    pub fn server_ids<I>(self, server_ids: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("server_ids", server_ids)
    }
}
