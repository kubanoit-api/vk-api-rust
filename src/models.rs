use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub type Extra = Map<String, Value>;

pub mod lenient {
    use serde::{Deserialize, Deserializer};

    pub fn bool<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Option::<serde_json::Value>::deserialize(deserializer)?;
        Ok(match value {
            Some(serde_json::Value::Bool(flag)) => Some(flag),
            Some(serde_json::Value::Number(number)) => Some(number.as_i64() != Some(0)),
            Some(serde_json::Value::String(text)) => Some(text != "0" && !text.is_empty()),
            _ => None,
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub id: i64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub screen_name: Option<String>,
    #[serde(default, deserialize_with = "lenient::bool")]
    pub is_closed: Option<bool>,
    #[serde(default, rename = "type")]
    pub kind: Option<Value>,
    #[serde(default)]
    pub is_admin: Option<i64>,
    #[serde(default)]
    pub admin_level: Option<i64>,
    #[serde(default)]
    pub is_member: Option<i64>,
    #[serde(default)]
    pub is_advertiser: Option<i64>,
    #[serde(default)]
    pub photo_50: Option<String>,
    #[serde(default)]
    pub photo_100: Option<String>,
    #[serde(default)]
    pub photo_200: Option<String>,
    #[serde(default)]
    pub photo_max: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub members_count: Option<i64>,
    #[serde(default)]
    pub verified: Option<i64>,
    #[serde(default)]
    pub site: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub screen_name: Option<String>,
    #[serde(default)]
    pub deactivated: Option<String>,
    #[serde(default, deserialize_with = "lenient::bool")]
    pub is_closed: Option<bool>,
    #[serde(default)]
    pub sex: Option<i64>,
    #[serde(default)]
    pub online: Option<i64>,
    #[serde(default)]
    pub photo_50: Option<String>,
    #[serde(default)]
    pub photo_100: Option<String>,
    #[serde(default)]
    pub photo_200: Option<String>,
    #[serde(default)]
    pub photo_max: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl User {
    pub fn display_name(&self) -> String {
        match (&self.first_name, &self.last_name) {
            (Some(first), Some(last)) => format!("{first} {last}"),
            (Some(first), None) => first.clone(),
            _ => self
                .name
                .clone()
                .or_else(|| self.screen_name.clone())
                .unwrap_or_else(|| self.id.to_string()),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LikesInfo {
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub user_likes: Option<i64>,
    #[serde(default)]
    pub can_like: Option<i64>,
    #[serde(default)]
    pub can_publish: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Comments {
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub can_post: Option<i64>,
    #[serde(default)]
    pub groups_can_post: Option<i64>,
    #[serde(default)]
    pub close_comments: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reposts {
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub wall_count: Option<i64>,
    #[serde(default)]
    pub mail_count: Option<i64>,
    #[serde(default)]
    pub user_reposted: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Views {
    #[serde(default)]
    pub count: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Post {
    pub id: i64,
    #[serde(default)]
    pub owner_id: Option<i64>,
    #[serde(default)]
    pub from_id: Option<i64>,
    #[serde(default)]
    pub signer_id: Option<i64>,
    #[serde(default)]
    pub created_by: Option<i64>,
    #[serde(default)]
    pub date: Option<i64>,
    #[serde(default)]
    pub edited: Option<i64>,
    #[serde(default)]
    pub post_id: Option<i64>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub post_type: Option<String>,
    #[serde(default)]
    pub attachments: Option<Vec<Value>>,
    #[serde(default)]
    pub post_source: Option<Value>,
    #[serde(default)]
    pub copy_history: Option<Vec<Post>>,
    #[serde(default)]
    pub likes: Option<LikesInfo>,
    #[serde(default)]
    pub comments: Option<Comments>,
    #[serde(default)]
    pub reposts: Option<Reposts>,
    #[serde(default)]
    pub views: Option<Views>,
    #[serde(default)]
    pub is_pinned: Option<i64>,
    #[serde(default)]
    pub can_edit: Option<i64>,
    #[serde(default)]
    pub can_delete: Option<i64>,
    #[serde(default)]
    pub can_pin: Option<i64>,
    #[serde(default)]
    pub marked_as_ads: Option<i64>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PostCreated {
    pub post_id: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RepostResult {
    #[serde(default)]
    pub success: i64,
    #[serde(default)]
    pub post_id: Option<i64>,
    #[serde(default)]
    pub reposts_count: Option<i64>,
    #[serde(default)]
    pub likes_count: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CommentThread {
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub can_post: Option<i64>,
    #[serde(default)]
    pub replies: Option<Vec<Comment>>,
    #[serde(default)]
    pub groups_can_post: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Comment {
    pub id: i64,
    #[serde(default)]
    pub owner_id: Option<i64>,
    #[serde(default)]
    pub post_id: Option<i64>,
    #[serde(default)]
    pub from_id: Option<i64>,
    #[serde(default)]
    pub date: Option<i64>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub reply_to_user: Option<i64>,
    #[serde(default)]
    pub reply_to_comment: Option<i64>,
    #[serde(default)]
    pub attachments: Option<Vec<Value>>,
    #[serde(default)]
    pub likes: Option<LikesInfo>,
    #[serde(default)]
    pub thread: Option<CommentThread>,
    #[serde(default)]
    pub parents_stack: Option<Vec<i64>>,
    #[serde(default, deserialize_with = "lenient::bool")]
    pub deleted: Option<bool>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: Option<i64>,
    #[serde(default)]
    pub cmid: Option<i64>,
    #[serde(default)]
    pub conversation_message_id: Option<i64>,
    #[serde(default)]
    pub peer_id: Option<i64>,
    #[serde(default)]
    pub from_id: Option<i64>,
    #[serde(default)]
    pub date: Option<i64>,
    #[serde(default)]
    pub random_id: Option<i64>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub out: Option<i64>,
    #[serde(default, deserialize_with = "lenient::bool")]
    pub important: Option<bool>,
    #[serde(default, deserialize_with = "lenient::bool")]
    pub is_hidden: Option<bool>,
    #[serde(default)]
    pub attachments: Option<Vec<Value>>,
    #[serde(default)]
    pub keyboard: Option<Value>,
    #[serde(default)]
    pub fwd_messages: Option<Vec<Value>>,
    #[serde(default)]
    pub reply_message: Option<Box<Message>>,
    #[serde(default)]
    pub action: Option<Value>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Peer {
    pub id: i64,
    #[serde(default)]
    pub local_id: Option<i64>,
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatSettings {
    pub id: i64,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub owner_id: Option<i64>,
    #[serde(default)]
    pub photo: Option<Value>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CanWrite {
    #[serde(default)]
    pub allowed: Option<bool>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Conversation {
    pub peer: Peer,
    #[serde(default)]
    pub in_read: Option<i64>,
    #[serde(default)]
    pub out_read: Option<i64>,
    #[serde(default)]
    pub in_read_cmid: Option<i64>,
    #[serde(default)]
    pub out_read_cmid: Option<i64>,
    #[serde(default)]
    pub unread_count: Option<i64>,
    #[serde(default, deserialize_with = "lenient::bool")]
    pub important: Option<bool>,
    #[serde(default)]
    pub unanswered: Option<bool>,
    #[serde(default)]
    pub can_write: Option<CanWrite>,
    #[serde(default)]
    pub last_message: Option<Message>,
    #[serde(default)]
    pub chat_settings: Option<ChatSettings>,
    #[serde(default)]
    pub current_keyboard: Option<Value>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ConversationEntry {
    WithMessage {
        conversation: Box<Conversation>,
        #[serde(default)]
        last_message: Option<Box<Message>>,
    },
    Plain(Box<Conversation>),
}

impl ConversationEntry {
    pub fn conversation(&self) -> &Conversation {
        match self {
            ConversationEntry::WithMessage { conversation, .. } => conversation,
            ConversationEntry::Plain(conversation) => conversation,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MessageSent {
    #[serde(default)]
    pub peer_id: Option<i64>,
    #[serde(default)]
    pub message_id: Option<i64>,
    #[serde(default)]
    pub cmid: Option<i64>,
    #[serde(default)]
    pub conversation_message_id: Option<i64>,
    #[serde(default)]
    pub random_id: Option<i64>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatCreated {
    pub chat_id: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InviteLink {
    pub link: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PhotoSize {
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub width: Option<i64>,
    #[serde(default)]
    pub height: Option<i64>,
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Photo {
    pub id: i64,
    #[serde(default)]
    pub album_id: Option<i64>,
    #[serde(default)]
    pub owner_id: Option<i64>,
    #[serde(default)]
    pub user_id: Option<i64>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub date: Option<i64>,
    #[serde(default)]
    pub sizes: Option<Vec<PhotoSize>>,
    #[serde(default, deserialize_with = "lenient::bool")]
    pub has_tags: Option<bool>,
    #[serde(default)]
    pub access_key: Option<String>,
    #[serde(default)]
    pub lat: Option<f64>,
    #[serde(default)]
    pub long: Option<f64>,
    #[serde(default)]
    pub post_id: Option<i64>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Photo {
    pub fn attachment(&self) -> Option<String> {
        self.owner_id
            .filter(|owner| *owner != 0)
            .map(|owner| format!("photo{owner}_{}", self.id))
    }

    pub fn largest(&self) -> Option<&PhotoSize> {
        self.sizes.as_ref().and_then(|sizes| {
            sizes
                .iter()
                .max_by_key(|size| size.width.unwrap_or(0) * size.height.unwrap_or(0))
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PhotoAlbum {
    pub id: i64,
    #[serde(default)]
    pub owner_id: Option<i64>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub created: Option<i64>,
    #[serde(default)]
    pub updated: Option<i64>,
    #[serde(default)]
    pub size: Option<i64>,
    #[serde(default)]
    pub thumb: Option<Photo>,
    #[serde(default)]
    pub privacy_view: Vec<Value>,
    #[serde(default)]
    pub privacy_comment: Vec<Value>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LikesCount {
    #[serde(default)]
    pub likes: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PostReach {
    pub post_id: i64,
    #[serde(default)]
    pub reach_subscribers: Option<i64>,
    #[serde(default)]
    pub reach_total: Option<i64>,
    #[serde(default)]
    pub links: Option<i64>,
    #[serde(default)]
    pub to_group: Option<i64>,
    #[serde(default)]
    pub join_group: Option<i64>,
    #[serde(default)]
    pub report: Option<i64>,
    #[serde(default)]
    pub hide: Option<i64>,
    #[serde(default)]
    pub unsubscribe: Option<i64>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "Value")]
pub struct Member {
    pub id: i64,
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub can_message: Option<bool>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl From<Value> for Member {
    fn from(value: Value) -> Self {
        match value.as_i64() {
            Some(id) => Self {
                id,
                ..Self::default()
            },
            None => {
                let fields: MemberFields = serde_json::from_value(value).unwrap_or_default();
                Self {
                    id: fields.id,
                    kind: fields.kind,
                    role: fields.role,
                    can_message: fields.can_message,
                    extra: fields.extra,
                }
            }
        }
    }
}

#[derive(Default, Deserialize)]
struct MemberFields {
    #[serde(default)]
    id: i64,
    #[serde(default, rename = "type")]
    kind: Option<String>,
    #[serde(default)]
    role: Option<String>,
    #[serde(default, deserialize_with = "lenient::bool")]
    can_message: Option<bool>,
    #[serde(flatten)]
    extra: Extra,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OnlineStatus {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub minutes: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TokenPermissions {
    #[serde(default)]
    pub mask: i64,
    #[serde(default)]
    pub permissions: Vec<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Feed<T> {
    #[serde(default)]
    pub count: i64,
    #[serde(default = "Vec::new")]
    pub items: Vec<T>,
    #[serde(default)]
    pub profiles: Vec<User>,
    #[serde(default)]
    pub groups: Vec<Group>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GroupsResponse {
    Object {
        #[serde(default = "Vec::new")]
        groups: Vec<Group>,
    },
    Array(Vec<Group>),
}

impl GroupsResponse {
    pub fn into_groups(self) -> Vec<Group> {
        match self {
            GroupsResponse::Object { groups } => groups,
            GroupsResponse::Array(groups) => groups,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UploadServer {
    #[serde(default)]
    pub upload_url: Option<String>,
    #[serde(default)]
    pub album_id: Option<i64>,
    #[serde(default)]
    pub user_id: Option<i64>,
    #[serde(default)]
    pub group_id: Option<i64>,
    #[serde(default)]
    pub server: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

pub fn upload_url(value: &Value) -> Option<&str> {
    value.get("upload_url")?.as_str()
}
