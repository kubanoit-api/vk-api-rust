# vk-api-client

Rust client for the [VK API](https://dev.vk.ru/method) 5.199: communities, wall, messages, photos, stats, `execute` batches and raw calls to any method.

## Install

Private crate, add it from GitHub:

```toml
[dependencies]
vk-api-client = { git = "https://github.com/kubanoit-api/vk-api-rust" }
```

For a private repository over HTTPS cargo needs the git credential helper: `cargo config net.git-cli true` or `CARGO_NET_GIT_CLI=true`.

Needs Tokio. Uses `reqwest` with `rustls`; no OpenSSL. Proxies come from the standard `HTTPS_PROXY` / `ALL_PROXY` variables.

## Quick start

```rust
use vk_api_client::{Client, Params};

let client = Client::new(token)?;

let groups = client.groups().get_by_id(["apiclub"]).fields(["members_count"]).send_groups().await?;
let created = client.wall().post(-123).message("hello").on_behalf_of_group(true).send_post().await?;
let sent = client.messages().send(2000000001).message("hi").send_message().await?;

let raw = client.call("utils.resolveScreenName", &Params::new().add("screen_name", "durov")).await?;
```

Tokens are user, community or service tokens; the client does not store them. `Client::anonymous()` sends no token.

## API

Every builder takes any extra parameter with `.param("key", value)` or `.raw("key", "value")`; typed methods are shortcuts over that.

| Method | VK API |
| --- | --- |
| `client.call(method, &params)` / `client.call_as::<T>(..)` | any method, raw JSON or typed `response` |
| `client.execute(&[("users.get", &params), ...])` | up to 25 calls in one `execute` request |
| `client.upload(UploadBytes)` / `client.photos().upload_*` | POST a file to a VK upload server |
| `client.groups()` | `get`, `get_by_id`, `members`, `managers`, `requests`, `banned`, `settings`, `edit`, `edit_manager`, `set_settings`, `online_status`, `disable_online`, `token_permissions`, `ban`, `unban`, `invite`, `is_member`, `callback_confirmation_code`, `callback_servers` |
| `client.wall()` | `post`, `edit`, `get`, `get_by_id`, `comments`, `comment`, `search`, `repost`, `delete`, `restore`, `pin`, `unpin`, `close_comments`, `open_comments`, `edit_comment`, `delete_comment`, `restore_comment`, `report_post` |
| `client.messages()` | `send`, `send_to_user`, `history`, `conversations`, `get_by_id`, `get_by_conversation_message_id`, `get_conversations_by_id`, `conversation_members`, `edit`, `delete`, `restore`, `pin`, `unpin`, `mark_as_read`, `mark_as_important`, `invite_link`, `is_allowed`, `search`, `search_conversations`, `create_chat`, `edit_chat`, `add_chat_user`, `remove_chat_user`, `delete_conversation`, `set_activity`, `send_reaction`, `allow_messages_from_group` |
| `client.photos()` | `get`, `get_by_id`, `albums`, `create_album`, `edit_album`, `delete_album`, `delete`, `restore`, `like`, `edit_caption`, `upload_wall_photo`, `upload_message_photo`, `upload_owner_cover`, `save_*`, `get_*_upload_server` |
| `client.stats()` | `get`, `post_reach`, `track_visitor` |
| `client.users()` | `get`, `me`, `followers`, `resolve_screen_name` |
| `client.likes()` | `add`, `add_from_group`, `delete`, `list`, `is_liked` |

Lists with `extended=1` return `Feed<T>` with `items`, `count`, `profiles` and `groups`.

### Params

`Params` is an ordered list of string parameters:

```rust
Params::new()
    .add("owner_id", -1)            // numbers, strings, bools (1/0)
    .list("fields", ["sex", "city"]) // joined with commas
    .opt("count", Some(20))
    .raw("keyboard", json_string)   // pre-rendered value
```

### Uploads

`upload_wall_photo(group_id, file_name, bytes, mime, caption)` runs the full `getWallUploadServer` → POST → `saveWallPhoto` flow. `upload_message_photo` and `upload_owner_cover` do the same for messages and the community cover. The access token is sent only to the API origin, never to the upload server.

### Errors

`Error::Vk(VkError)` carries the VK `error_code`, `error_msg` and the complete error object in `raw` (`request_params`, `captcha_sid`, `redirect_uri`, `execute_errors`); helpers: `is_auth_failed`, `is_access_denied`, `is_captcha`, `is_flood`. `Error::Http` is a non-JSON response, `Error::Transport` a network failure.

VK error 6 (too many requests per second) and HTTP 429 are retried automatically up to 2 times; `Client::with_flood_retries(n)` changes that.

### Models

Typed objects (`Group`, `User`, `Post`, `Comment`, `Message`, `Conversation`, `Photo`, ...) keep every field they do not know in `extra`, so nothing is lost.

## Version

Defaults to API 5.199 (`DEFAULT_API_VERSION`) against `api.vk.ru`; `Client::with_api_version` and `with_base_url` override both. Parameter names follow the 5.199 schema: messages are addressed by `cmid`, `wall.post` has no `topic_id`, scheduled posts are listed with `wall.get filter=postponed`.

## License

MIT
