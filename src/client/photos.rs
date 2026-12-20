use super::{Client, UploadBytes, wrap_request};
use crate::error::{Error, Result};
use crate::models::{Feed, LikesCount, Photo, PhotoAlbum, UploadServer};
use crate::params::Param;
use serde_json::Value;

pub struct Photos<'a> {
    client: &'a Client,
}

wrap_request!(PhotosGet);
wrap_request!(PhotosAlbums);

impl<'a> Photos<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn get_wall_upload_server(&self, group_id: impl Param) -> Result<UploadServer> {
        self.client
            .request("photos.getWallUploadServer")
            .param("group_id", group_id)
            .send_as()
            .await
    }

    pub async fn save_wall_photo(
        &self,
        group_id: impl Param,
        upload: &Value,
    ) -> Result<Vec<Photo>> {
        self.client
            .request("photos.saveWallPhoto")
            .param("group_id", group_id)
            .upload_fields(upload)?
            .send_as()
            .await
    }

    pub async fn upload_wall_photo(
        &self,
        group_id: impl Param,
        file_name: &str,
        bytes: &[u8],
        mime: Option<&str>,
        caption: Option<&str>,
    ) -> Result<Vec<Photo>> {
        let group_id = group_id.param();
        let server = self.get_wall_upload_server(&group_id).await?;
        let upload = self
            .client
            .upload(
                UploadBytes::new(upload_url(&server)?, "photo", file_name, bytes).with_mime(mime),
            )
            .await?;
        let mut request = self
            .client
            .request("photos.saveWallPhoto")
            .param("group_id", group_id)
            .upload_fields(&upload)?;
        if let Some(caption) = caption {
            request = request.param("caption", caption);
        }
        request.send_as().await
    }

    pub async fn get_messages_upload_server(&self, peer_id: impl Param) -> Result<UploadServer> {
        self.client
            .request("photos.getMessagesUploadServer")
            .param("peer_id", peer_id)
            .send_as()
            .await
    }

    pub async fn save_messages_photo(&self, upload: &Value) -> Result<Vec<Photo>> {
        self.client
            .request("photos.saveMessagesPhoto")
            .upload_fields(upload)?
            .send_as()
            .await
    }

    pub async fn upload_message_photo(
        &self,
        peer_id: impl Param,
        file_name: &str,
        bytes: &[u8],
        mime: Option<&str>,
    ) -> Result<Vec<Photo>> {
        let server = self.get_messages_upload_server(peer_id).await?;
        let upload = self
            .client
            .upload(
                UploadBytes::new(upload_url(&server)?, "photo", file_name, bytes).with_mime(mime),
            )
            .await?;
        self.save_messages_photo(&upload).await
    }

    pub async fn get_owner_cover_upload_server(
        &self,
        group_id: impl Param,
    ) -> Result<UploadServer> {
        self.client
            .request("photos.getOwnerCoverPhotoUploadServer")
            .param("group_id", group_id)
            .send_as()
            .await
    }

    pub async fn save_owner_cover_photo(&self, upload: &Value) -> Result<Value> {
        self.client
            .request("photos.saveOwnerCoverPhoto")
            .upload_fields(upload)?
            .send()
            .await
    }

    pub async fn upload_owner_cover(
        &self,
        group_id: impl Param,
        file_name: &str,
        bytes: &[u8],
        mime: Option<&str>,
    ) -> Result<Value> {
        let server = self.get_owner_cover_upload_server(group_id).await?;
        let upload = self
            .client
            .upload(
                UploadBytes::new(upload_url(&server)?, "photo", file_name, bytes).with_mime(mime),
            )
            .await?;
        self.save_owner_cover_photo(&upload).await
    }

    pub fn get(&self, owner_id: impl Param) -> PhotosGet<'a> {
        PhotosGet::new(self.client, "photos.get").map(|request| request.param("owner_id", owner_id))
    }

    pub async fn get_by_id<I>(&self, photos: I) -> Result<Vec<Photo>>
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.client
            .request("photos.getById")
            .param_list("photos", photos)
            .send_as()
            .await
    }

    pub fn albums(&self, owner_id: impl Param) -> PhotosAlbums<'a> {
        PhotosAlbums::new(self.client, "photos.getAlbums")
            .map(|request| request.param("owner_id", owner_id))
    }

    pub async fn create_album(
        &self,
        title: impl Into<String>,
        group_id: Option<impl Param>,
    ) -> Result<Value> {
        let request = self
            .client
            .request("photos.createAlbum")
            .param("title", title.into());
        match group_id {
            Some(group_id) => request.param("group_id", group_id).send().await,
            None => request.send().await,
        }
    }

    pub async fn edit_album(
        &self,
        album_id: impl Param,
        title: impl Into<String>,
        description: Option<impl Into<String>>,
    ) -> Result<bool> {
        let mut request = self
            .client
            .request("photos.editAlbum")
            .param("album_id", album_id)
            .param("title", title.into());
        if let Some(description) = description {
            request = request.param("description", description.into());
        }
        request
            .send_as::<Value>()
            .await
            .map(|value| super::request::is_ok(&value))
    }

    pub async fn delete_album(&self, album_id: impl Param) -> Result<bool> {
        self.client
            .request("photos.deleteAlbum")
            .param("album_id", album_id)
            .send_as::<Value>()
            .await
            .map(|value| super::request::is_ok(&value))
    }

    pub async fn delete(&self, owner_id: impl Param, photo_id: impl Param) -> Result<bool> {
        self.client
            .request("photos.delete")
            .param("owner_id", owner_id)
            .param("photo_id", photo_id)
            .send_as::<Value>()
            .await
            .map(|value| super::request::is_ok(&value))
    }

    pub async fn restore(&self, owner_id: impl Param, photo_id: impl Param) -> Result<bool> {
        self.client
            .request("photos.restore")
            .param("owner_id", owner_id)
            .param("photo_id", photo_id)
            .send_as::<Value>()
            .await
            .map(|value| super::request::is_ok(&value))
    }

    pub async fn like(&self, owner_id: impl Param, photo_id: impl Param) -> Result<LikesCount> {
        self.client
            .request("photos.putLike")
            .param("owner_id", owner_id)
            .param("photo_id", photo_id)
            .send_as()
            .await
    }

    pub async fn edit_caption(
        &self,
        owner_id: impl Param,
        photo_id: impl Param,
        caption: impl Into<String>,
    ) -> Result<bool> {
        self.client
            .request("photos.edit")
            .param("owner_id", owner_id)
            .param("photo_id", photo_id)
            .param("caption", caption.into())
            .send_as::<Value>()
            .await
            .map(|value| super::request::is_ok(&value))
    }
}

fn upload_url(server: &UploadServer) -> Result<&str> {
    server
        .upload_url
        .as_deref()
        .ok_or_else(|| Error::InvalidMethod("no upload_url in response".to_string()))
}

impl<'a> PhotosGet<'a> {
    pub fn album_id(self, album_id: impl Param) -> Self {
        self.param("album_id", album_id)
    }

    pub fn photo_ids<I>(self, photo_ids: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("photo_ids", photo_ids)
    }

    pub fn rev(self, rev: bool) -> Self {
        self.param("rev", rev)
    }

    pub fn extended(self, extended: bool) -> Self {
        self.param("extended", extended)
    }

    pub fn photo_sizes(self, enabled: bool) -> Self {
        self.param("photo_sizes", enabled)
    }

    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub async fn send_feed(self) -> Result<Feed<Photo>> {
        self.0.send_as().await
    }
}

impl<'a> PhotosAlbums<'a> {
    pub fn album_ids<I>(self, album_ids: I) -> Self
    where
        I: IntoIterator,
        I::Item: Param,
    {
        self.param_list("album_ids", album_ids)
    }

    pub fn offset(self, offset: impl Param) -> Self {
        self.param("offset", offset)
    }

    pub fn count(self, count: impl Param) -> Self {
        self.param("count", count)
    }

    pub fn need_system(self, enabled: bool) -> Self {
        self.param("need_system", enabled)
    }

    pub fn need_covers(self, enabled: bool) -> Self {
        self.param("need_covers", enabled)
    }

    pub fn photo_sizes(self, enabled: bool) -> Self {
        self.param("photo_sizes", enabled)
    }

    pub async fn send_feed(self) -> Result<Feed<PhotoAlbum>> {
        self.0.send_as().await
    }
}
