use super::{Client, wrap_request};
use crate::error::Result;
use crate::models::{Comment, Feed, Post, PostCreated, RepostResult};
use crate::params::Param;

pub struct Wall<'a> {
    client: &'a Client,
}

wrap_request!(WallPost);
wrap_request!(WallGet);
wrap_request!(WallGetById);
wrap_request!(WallGetComments);
wrap_request!(WallCreateComment);
wrap_request!(WallSearch);
wrap_request!(WallRepost);

impl<'a> Wall<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub fn post(&self, owner_id: impl Param) -> WallPost<'a> {
        WallPost::new(self.client, "wall.post").map(|request| request.param("owner_id", owner_id))
    }

    pub fn edit(&self, owner_id: impl Param, post_id: impl Param) -> EditPost<'a> {
        EditPost::new(self.client, "wall.edit").map(|request| {
            request
                .param("owner_id", owner_id)
                .param("post_id", post_id)
        })
    }

    pub fn get(&self, owner: impl Param) -> WallGet<'a> {
        let owner = owner.param();
        let request = match owner.parse::<i64>() {
            Ok(id) => self.client.request("wall.get").param("owner_id", id),
            Err(_) => self.client.request("wall.get").param("domain", owner),
        };
        WallGet::new(self.client, "wall.get").map(|_| request)
    }

    pub fn get_by_id<I>(&self, posts: I) -> WallGetById<'a>
    where
        I: IntoIterator,
        I::Item: Param,
    {
        WallGetById::new(self.client, "wall.getById")
            .map(|request| request.param_list("posts", posts))
    }

    pub fn comments(&self, owner_id: impl Param, post_id: impl Param) -> WallGetComments<'a> {
        WallGetComments::new(self.client, "wall.getComments").map(|request| {
            request
                .param("owner_id", owner_id)
                .param("post_id", post_id)
        })
    }

    pub fn comment(&self, owner_id: impl Param, post_id: impl Param) -> WallCreateComment<'a> {
        WallCreateComment::new(self.client, "wall.createComment").map(|request| {
            request
                .param("owner_id", owner_id)
                .param("post_id", post_id)
        })
    }

    pub fn search(&self, owner: impl Param) -> WallSearch<'a> {
        let owner = owner.param();
        let request = match owner.parse::<i64>() {
            Ok(id) => self.client.request("wall.search").param("owner_id", id),
            Err(_) => self.client.request("wall.search").param("domain", owner),
        };
        WallSearch::new(self.client, "wall.search").map(|_| request)
    }

    pub fn repost(&self, object: impl Into<String>) -> WallRepost<'a> {
        WallRepost::new(self.client, "wall.repost")
            .map(|request| request.param("object", object.into()))
    }

    pub async fn delete(&self, owner_id: impl Param, post_id: impl Param) -> Result<bool> {
        self.ok("wall.delete")
            .param("owner_id", owner_id)
            .param("post_id", post_id)
            .send_ok()
            .await
    }

    pub async fn restore(&self, owner_id: impl Param, post_id: impl Param) -> Result<bool> {
        self.ok("wall.restore")
            .param("owner_id", owner_id)
            .param("post_id", post_id)
            .send_ok()
            .await
    }

    pub async fn pin(&self, owner_id: impl Param, post_id: impl Param) -> Result<bool> {
        self.ok("wall.pin")
            .param("owner_id", owner_id)
            .param("post_id", post_id)
            .send_ok()
            .await
    }

    pub async fn unpin(&self, owner_id: impl Param, post_id: impl Param) -> Result<bool> {
        self.ok("wall.unpin")
            .param("owner_id", owner_id)
            .param("post_id", post_id)
            .send_ok()
            .await
    }

    pub async fn close_comments(&self, owner_id: impl Param, post_id: impl Param) -> Result<bool> {
        self.ok("wall.closeComments")
            .param("owner_id", owner_id)
            .param("post_id", post_id)
            .send_ok()
            .await
    }

    pub async fn open_comments(&self, owner_id: impl Param, post_id: impl Param) -> Result<bool> {
        self.ok("wall.openComments")
            .param("owner_id", owner_id)
            .param("post_id", post_id)
            .send_ok()
            .await
    }

    pub async fn edit_comment(
        &self,
        owner_id: impl Param,
        post_id: impl Param,
        comment_id: impl Param,
        message: impl Into<String>,
    ) -> Result<bool> {
        self.ok("wall.editComment")
            .param("owner_id", owner_id)
            .param("post_id", post_id)
            .param("comment_id", comment_id)
            .param("message", message.into())
            .send_ok()
            .await
    }

    pub async fn delete_comment(
        &self,
        owner_id: impl Param,
        post_id: impl Param,
        comment_id: impl Param,
    ) -> Result<bool> {
        self.ok("wall.deleteComment")
            .param("owner_id", owner_id)
            .param("post_id", post_id)
            .param("comment_id", comment_id)
            .send_ok()
            .await
    }

    pub async fn restore_comment(
        &self,
        owner_id: impl Param,
        comment_id: impl Param,
    ) -> Result<bool> {
        self.ok("wall.restoreComment")
            .param("owner_id", owner_id)
            .param("comment_id", comment_id)
            .send_ok()
            .await
    }

    pub async fn report_post(
        &self,
        owner_id: impl Param,
        post_id: impl Param,
        reason: impl Param,
    ) -> Result<bool> {
        self.ok("wall.reportPost")
            .param("owner_id", owner_id)
            .param("post_id", post_id)
            .param("reason", reason)
            .send_ok()
            .await
    }

    fn ok(&self, method: &'static str) -> super::Request<'a> {
        self.client.request(method)
    }
}

wrap_request!(EditPost);

impl<'a> EditPost<'a> {
    pub fn message(self, message: impl Into<String>) -> Self {
        self.param("message", message.into())
    }

    pub fn attachments<I>(self, attachments: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("attachments", attachments)
    }

    pub fn signed(self, enabled: bool) -> Self {
        self.param("signed", enabled)
    }

    pub fn friends_only(self, enabled: bool) -> Self {
        self.param("friends_only", enabled)
    }

    pub fn publish_date(self, date: impl Param) -> Self {
        self.param("publish_date", date)
    }

    pub fn lat(self, lat: impl Param) -> Self {
        self.param("lat", lat)
    }

    pub fn long(self, long: impl Param) -> Self {
        self.param("long", long)
    }

    pub fn place_id(self, place_id: impl Param) -> Self {
        self.param("place_id", place_id)
    }

    pub fn mark_as_ads(self, enabled: bool) -> Self {
        self.param("mark_as_ads", enabled)
    }

    pub fn close_comments(self, enabled: bool) -> Self {
        self.param("close_comments", enabled)
    }

    pub fn copyright(self, copyright: impl Into<String>) -> Self {
        self.param("copyright", copyright.into())
    }
}

impl<'a> WallPost<'a> {
    pub fn message(self, message: impl Into<String>) -> Self {
        self.param("message", message.into())
    }

    pub fn attachments<I>(self, attachments: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("attachments", attachments)
    }

    pub fn on_behalf_of_group(self, enabled: bool) -> Self {
        self.param("from_group", enabled)
    }

    pub fn signed(self, enabled: bool) -> Self {
        self.param("signed", enabled)
    }

    pub fn friends_only(self, enabled: bool) -> Self {
        self.param("friends_only", enabled)
    }

    pub fn publish_date(self, date: impl Param) -> Self {
        self.param("publish_date", date)
    }

    pub fn lat(self, lat: impl Param) -> Self {
        self.param("lat", lat)
    }

    pub fn long(self, long: impl Param) -> Self {
        self.param("long", long)
    }

    pub fn place_id(self, place_id: impl Param) -> Self {
        self.param("place_id", place_id)
    }

    pub fn guid(self, guid: impl Into<String>) -> Self {
        self.param("guid", guid.into())
    }

    pub fn post_id(self, post_id: impl Param) -> Self {
        self.param("post_id", post_id)
    }

    pub fn mark_as_ads(self, enabled: bool) -> Self {
        self.param("mark_as_ads", enabled)
    }

    pub fn close_comments(self, enabled: bool) -> Self {
        self.param("close_comments", enabled)
    }

    pub fn mute_notifications(self, enabled: bool) -> Self {
        self.param("mute_notifications", enabled)
    }

    pub fn link_title(self, title: impl Into<String>) -> Self {
        self.param("link_title", title.into())
    }

    pub fn link_photo_id(self, photo_id: impl Param) -> Self {
        self.param("link_photo_id", photo_id)
    }

    pub fn copyright(self, copyright: impl Into<String>) -> Self {
        self.param("copyright", copyright.into())
    }

    pub async fn send_post(self) -> Result<PostCreated> {
        self.0.send_as().await
    }
}

impl<'a> WallRepost<'a> {
    pub fn message(self, message: impl Into<String>) -> Self {
        self.param("message", message.into())
    }

    pub fn group_id(self, group_id: impl Param) -> Self {
        self.param("group_id", group_id)
    }

    pub fn mark_as_ads(self, enabled: bool) -> Self {
        self.param("mark_as_ads", enabled)
    }

    pub async fn send_repost(self) -> Result<RepostResult> {
        self.0.send_as().await
    }
}

impl<'a> WallGet<'a> {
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

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub async fn send_feed(self) -> Result<Feed<Post>> {
        self.0.send_as().await
    }
}

impl<'a> WallGetById<'a> {
    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }

    pub fn copy_history_depth(self, depth: impl Param) -> Self {
        self.param("copy_history_depth", depth)
    }

    pub fn fields<I>(self, fields: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("fields", fields)
    }

    pub async fn send_feed(self) -> Result<Feed<Post>> {
        self.0.send_as().await
    }

    pub async fn send_posts(self) -> Result<Vec<Post>> {
        self.0.send_as().await
    }
}

impl<'a> WallGetComments<'a> {
    pub fn need_likes(self, enabled: bool) -> Self {
        self.param("need_likes", enabled)
    }

    pub fn start_comment_id(self, id: impl Param) -> Self {
        self.param("start_comment_id", id)
    }

    pub fn comment_id(self, id: impl Param) -> Self {
        self.param("comment_id", id)
    }

    pub fn thread_items_count(self, count: impl Param) -> Self {
        self.param("thread_items_count", count)
    }

    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn sort(self, sort: impl Param) -> Self {
        self.param("sort", sort)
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

    pub async fn send_feed(self) -> Result<Feed<Comment>> {
        self.0.send_as().await
    }

    pub async fn send_comments(self) -> Result<Vec<Comment>> {
        self.0.send_as().await
    }
}

impl<'a> WallCreateComment<'a> {
    pub fn message(self, message: impl Into<String>) -> Self {
        self.param("message", message.into())
    }

    pub fn attachments<I>(self, attachments: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("attachments", attachments)
    }

    pub fn on_behalf_of_group(self, enabled: bool) -> Self {
        self.param("from_group", enabled)
    }

    pub fn reply_to(self, comment_id: impl Param) -> Self {
        self.param("reply_to_comment", comment_id)
    }

    pub fn sticker_id(self, sticker_id: impl Param) -> Self {
        self.param("sticker_id", sticker_id)
    }

    pub fn guid(self, guid: impl Into<String>) -> Self {
        self.param("guid", guid.into())
    }

    pub async fn send_comment(self) -> Result<Comment> {
        self.0.send_as().await
    }
}

impl<'a> WallSearch<'a> {
    pub fn query(self, query: impl Into<String>) -> Self {
        self.param("query", query.into())
    }

    pub fn owners_only(self, enabled: bool) -> Self {
        self.param("owners_only", enabled)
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

    pub async fn send_feed(self) -> Result<Feed<Post>> {
        self.0.send_as().await
    }
}
