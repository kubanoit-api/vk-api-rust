use super::{Client, wrap_request};
use crate::error::Result;
use crate::models::{ChatCreated, ConversationEntry, Feed, InviteLink, Message, MessageSent};
use crate::params::Param;
use serde_json::Value;

pub struct Messages<'a> {
    client: &'a Client,
}

wrap_request!(MessagesSend);
wrap_request!(MessagesHistory);
wrap_request!(MessagesConversations);
wrap_request!(MessagesGetById);
wrap_request!(MessagesEdit);
wrap_request!(MessagesDelete);
wrap_request!(MessagesSearch);
wrap_request!(MessagesSearchConversations);

impl<'a> Messages<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub fn send(&self, peer_id: impl Param) -> MessagesSend<'a> {
        MessagesSend::new(self.client, "messages.send")
            .map(|request| request.param("peer_id", peer_id))
    }

    pub fn send_to_user(&self, user_id: impl Param) -> MessagesSend<'a> {
        MessagesSend::new(self.client, "messages.send")
            .map(|request| request.param("user_id", user_id))
    }

    pub fn history(&self, peer_id: impl Param) -> MessagesHistory<'a> {
        MessagesHistory::new(self.client, "messages.getHistory")
            .map(|request| request.param("peer_id", peer_id))
    }

    pub fn conversations(&self) -> MessagesConversations<'a> {
        MessagesConversations::new(self.client, "messages.getConversations")
    }

    pub fn get_by_id(&self) -> MessagesGetById<'a> {
        MessagesGetById::new(self.client, "messages.getById")
    }

    pub fn get_by_conversation_message_id<I>(
        &self,
        peer_id: impl Param,
        ids: I,
    ) -> MessagesGetById<'a>
    where
        I: IntoIterator,
        I::Item: Param,
    {
        MessagesGetById::new(self.client, "messages.getByConversationMessageId").map(|request| {
            request
                .param("peer_id", peer_id)
                .param_list("conversation_message_ids", ids)
        })
    }

    pub async fn get_conversations_by_id<I>(&self, peer_ids: I) -> Result<Feed<ConversationEntry>>
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.client
            .request("messages.getConversationsById")
            .param_list("peer_ids", peer_ids)
            .send_as()
            .await
    }

    pub async fn get_conversation_members(&self, peer_id: impl Param) -> Result<Value> {
        self.client
            .request("messages.getConversationMembers")
            .param("peer_id", peer_id)
            .send()
            .await
    }

    pub fn conversation_members(&self, peer_id: impl Param) -> ConversationMembers<'a> {
        ConversationMembers::new(self.client, "messages.getConversationMembers")
            .map(|request| request.param("peer_id", peer_id))
    }

    pub fn edit(&self, peer_id: impl Param, cmid: impl Param) -> MessagesEdit<'a> {
        MessagesEdit::new(self.client, "messages.edit")
            .map(|request| request.param("peer_id", peer_id).param("cmid", cmid))
    }

    pub fn delete(&self) -> MessagesDelete<'a> {
        MessagesDelete::new(self.client, "messages.delete")
    }

    pub async fn restore(&self, peer_id: impl Param, cmid: impl Param) -> Result<Value> {
        self.client
            .request("messages.restore")
            .param("peer_id", peer_id)
            .param("cmid", cmid)
            .send()
            .await
    }

    pub async fn pin(&self, peer_id: impl Param, cmid: impl Param) -> Result<Value> {
        self.client
            .request("messages.pin")
            .param("peer_id", peer_id)
            .param("cmid", cmid)
            .send()
            .await
    }

    pub async fn unpin(&self, peer_id: impl Param) -> Result<Value> {
        self.client
            .request("messages.unpin")
            .param("peer_id", peer_id)
            .send()
            .await
    }

    pub fn mark_as_read(&self, peer_id: impl Param) -> MarkAsRead<'a> {
        MarkAsRead::new(self.client, "messages.markAsRead")
            .map(|request| request.param("peer_id", peer_id))
    }

    pub async fn mark_as_important<I>(&self, message_ids: I, important: bool) -> Result<Value>
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.client
            .request("messages.markAsImportant")
            .param_list("message_ids", message_ids)
            .param("important", important)
            .send()
            .await
    }

    pub fn invite_link(&self, peer_id: impl Param) -> InviteLinkRequest<'a> {
        InviteLinkRequest::new(self.client, "messages.getInviteLink")
            .map(|request| request.param("peer_id", peer_id))
    }

    pub async fn is_allowed(&self, group_id: impl Param, user_id: impl Param) -> Result<bool> {
        let value = self
            .client
            .request("messages.isMessagesFromGroupAllowed")
            .param("group_id", group_id)
            .param("user_id", user_id)
            .send()
            .await?;
        Ok(value
            .get("is_allowed")
            .and_then(Value::as_bool)
            .unwrap_or(false))
    }

    pub fn search(&self, query: impl Into<String>) -> MessagesSearch<'a> {
        MessagesSearch::new(self.client, "messages.search")
            .map(|request| request.param("q", query.into()))
    }

    pub fn search_conversations(
        &self,
        query: impl Into<String>,
    ) -> MessagesSearchConversations<'a> {
        MessagesSearchConversations::new(self.client, "messages.searchConversations")
            .map(|request| request.param("q", query.into()))
    }

    pub async fn create_chat<I>(&self, user_ids: I, title: impl Into<String>) -> Result<ChatCreated>
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.client
            .request("messages.createChat")
            .param_list("user_ids", user_ids)
            .param("title", title.into())
            .send_as()
            .await
    }

    pub async fn edit_chat(&self, chat_id: impl Param, title: impl Into<String>) -> Result<bool> {
        self.client
            .request("messages.editChat")
            .param("chat_id", chat_id)
            .param("title", title.into())
            .send_as::<Value>()
            .await
            .map(|value| super::request::is_ok(&value))
    }

    pub async fn add_chat_user(&self, chat_id: impl Param, user_id: impl Param) -> Result<bool> {
        self.client
            .request("messages.addChatUser")
            .param("chat_id", chat_id)
            .param("user_id", user_id)
            .send_as::<Value>()
            .await
            .map(|value| super::request::is_ok(&value))
    }

    pub async fn remove_chat_user(&self, chat_id: impl Param, user_id: impl Param) -> Result<bool> {
        self.client
            .request("messages.removeChatUser")
            .param("chat_id", chat_id)
            .param("user_id", user_id)
            .send_as::<Value>()
            .await
            .map(|value| super::request::is_ok(&value))
    }

    pub async fn delete_conversation(&self, peer_id: impl Param) -> Result<Value> {
        self.client
            .request("messages.deleteConversation")
            .param("peer_id", peer_id)
            .send()
            .await
    }

    pub async fn set_activity(&self, peer_id: impl Param, kind: impl Param) -> Result<Value> {
        self.client
            .request("messages.setActivity")
            .param("peer_id", peer_id)
            .param("type", kind)
            .send()
            .await
    }

    pub async fn send_reaction(
        &self,
        peer_id: impl Param,
        cmid: impl Param,
        reaction_id: impl Param,
    ) -> Result<Value> {
        self.client
            .request("messages.sendReaction")
            .param("peer_id", peer_id)
            .param("cmid", cmid)
            .param("reaction_id", reaction_id)
            .send()
            .await
    }

    pub async fn allow_messages_from_group(
        &self,
        group_id: impl Param,
        key: impl Into<String>,
    ) -> Result<Value> {
        self.client
            .request("messages.allowMessagesFromGroup")
            .param("group_id", group_id)
            .param("key", key.into())
            .send()
            .await
    }
}

impl<'a> MessagesSend<'a> {
    pub fn message(self, message: impl Into<String>) -> Self {
        self.param("message", message.into())
    }

    pub fn attachment(self, attachment: impl Into<String>) -> Self {
        self.param("attachment", attachment.into())
    }

    pub fn attachments<I>(self, attachments: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("attachment", attachments)
    }

    pub fn reply_to(self, cmid: impl Param) -> Self {
        self.param("reply_to", cmid)
    }

    pub fn forward<I>(self, cmids: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("forward_messages", cmids)
    }

    pub fn sticker_id(self, sticker_id: impl Param) -> Self {
        self.param("sticker_id", sticker_id)
    }

    pub fn keyboard(self, keyboard: impl Into<String>) -> Self {
        self.param("keyboard", keyboard.into())
    }

    pub fn template(self, template: impl Into<String>) -> Self {
        self.param("template", template.into())
    }

    pub fn payload(self, payload: impl Into<String>) -> Self {
        self.param("payload", payload.into())
    }

    pub fn lat(self, lat: impl Param) -> Self {
        self.param("lat", lat)
    }

    pub fn long(self, long: impl Param) -> Self {
        self.param("long", long)
    }

    pub fn dont_parse_links(self, enabled: bool) -> Self {
        self.param("dont_parse_links", enabled)
    }

    pub fn disable_mentions(self, enabled: bool) -> Self {
        self.param("disable_mentions", enabled)
    }

    pub fn intent(self, intent: impl Into<String>) -> Self {
        self.param("intent", intent.into())
    }

    pub fn subscribe_id(self, subscribe_id: impl Param) -> Self {
        self.param("subscribe_id", subscribe_id)
    }

    pub fn random_id(self, random_id: impl Param) -> Self {
        self.param("random_id", random_id)
    }

    pub async fn send_message(self) -> Result<MessageSent> {
        self.0.send_as().await
    }
}

impl<'a> MessagesHistory<'a> {
    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn start_message_id(self, id: impl Param) -> Self {
        self.param("start_message_id", id)
    }

    pub fn rev(self, rev: impl Param) -> Self {
        self.param("rev", rev)
    }

    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub fn group_id(self, group_id: impl Param) -> Self {
        self.param("group_id", group_id)
    }

    pub async fn send_feed(self) -> Result<Feed<Message>> {
        self.0.send_as().await
    }
}

impl<'a> MessagesConversations<'a> {
    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn filter(self, filter: impl Param) -> Self {
        self.param("filter", filter)
    }

    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }

    pub fn start_message_id(self, id: impl Param) -> Self {
        self.param("start_message_id", id)
    }

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub fn group_id(self, group_id: impl Param) -> Self {
        self.param("group_id", group_id)
    }

    pub async fn send_feed(self) -> Result<Feed<ConversationEntry>> {
        self.0.send_as().await
    }
}

impl<'a> MessagesGetById<'a> {
    pub fn cmids<I>(self, cmids: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("cmids", cmids)
    }

    pub fn message_ids<I>(self, message_ids: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("message_ids", message_ids)
    }

    pub fn peer_id(self, peer_id: impl Param) -> Self {
        self.param("peer_id", peer_id)
    }

    pub fn preview_length(self, length: impl Param) -> Self {
        self.param("preview_length", length)
    }

    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub fn group_id(self, group_id: impl Param) -> Self {
        self.param("group_id", group_id)
    }

    pub async fn send_feed(self) -> Result<Feed<Message>> {
        self.0.send_as().await
    }
}

wrap_request!(ConversationMembers);
wrap_request!(MarkAsRead);
wrap_request!(InviteLinkRequest);

impl<'a> ConversationMembers<'a> {
    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub fn member_ids<I>(self, member_ids: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("member_ids", member_ids)
    }
}

impl<'a> MarkAsRead<'a> {
    pub fn start_message_id(self, id: impl Param) -> Self {
        self.param("start_message_id", id)
    }

    pub fn up_to_cmid(self, cmid: impl Param) -> Self {
        self.param("up_to_cmid", cmid)
    }

    pub fn mark_conversation(self, enabled: bool) -> Self {
        self.param("mark_conversation_as_read", enabled)
    }

    pub fn group_id(self, group_id: impl Param) -> Self {
        self.param("group_id", group_id)
    }
}

impl<'a> InviteLinkRequest<'a> {
    pub fn reset(self, reset: bool) -> Self {
        self.param("reset", reset)
    }

    pub fn group_id(self, group_id: impl Param) -> Self {
        self.param("group_id", group_id)
    }

    pub async fn send_link(self) -> Result<InviteLink> {
        self.0.send_as().await
    }
}

impl<'a> MessagesEdit<'a> {
    pub fn message(self, message: impl Into<String>) -> Self {
        self.param("message", message.into())
    }

    pub fn attachments<I>(self, attachments: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("attachment", attachments)
    }

    pub fn keep_forward(self, enabled: bool) -> Self {
        self.param("keep_forward_messages", enabled)
    }

    pub fn keep_snippets(self, enabled: bool) -> Self {
        self.param("keep_snippets", enabled)
    }

    pub fn dont_parse_links(self, enabled: bool) -> Self {
        self.param("dont_parse_links", enabled)
    }

    pub fn disable_mentions(self, enabled: bool) -> Self {
        self.param("disable_mentions", enabled)
    }

    pub fn keyboard(self, keyboard: impl Into<String>) -> Self {
        self.param("keyboard", keyboard.into())
    }

    pub fn template(self, template: impl Into<String>) -> Self {
        self.param("template", template.into())
    }

    pub fn message_id(self, message_id: impl Param) -> Self {
        self.param("message_id", message_id)
    }
}

impl<'a> MessagesDelete<'a> {
    pub fn cmids<I>(self, cmids: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("cmids", cmids)
    }

    pub fn message_ids<I>(self, message_ids: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("message_ids", message_ids)
    }

    pub fn peer_id(self, peer_id: impl Param) -> Self {
        self.param("peer_id", peer_id)
    }

    pub fn spam(self, spam: bool) -> Self {
        self.param("spam", spam)
    }

    pub fn delete_for_all(self, enabled: bool) -> Self {
        self.param("delete_for_all", enabled)
    }

    pub fn group_id(self, group_id: impl Param) -> Self {
        self.param("group_id", group_id)
    }
}

impl<'a> MessagesSearch<'a> {
    pub fn peer_id(self, peer_id: impl Param) -> Self {
        self.param("peer_id", peer_id)
    }

    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub async fn send_feed(self) -> Result<Feed<Message>> {
        self.0.send_as().await
    }
}

impl<'a> MessagesSearchConversations<'a> {
    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub fn group_id(self, group_id: impl Param) -> Self {
        self.param("group_id", group_id)
    }

    pub async fn send_feed(self) -> Result<Feed<ConversationEntry>> {
        self.0.send_as().await
    }
}
