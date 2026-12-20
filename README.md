# vk-api-client

Rust client for the [VK API](https://dev.vk.ru/method) 5.199: communities, wall, messages, photos, stats, `execute` batches and raw calls to any method. Needs Tokio, uses `reqwest` with `rustls`.

## Install

```toml
[dependencies]
vk-api-client = { git = "https://github.com/kubanoit-api/vk-api-rust" }
```

## Quick start

```rust
use vk_api_client::{Client, Params};

let client = Client::new(token)?;

let groups = client.groups().get_by_id(["apiclub"]).send_groups().await?;
let post = client.wall().post(-123).message("hello").on_behalf_of_group(true).send_post().await?;
let sent = client.messages().send(2000000001).message("hi").send_message().await?;

let raw = client.call("utils.resolveScreenName", &Params::new().add("screen_name", "durov")).await?;
```

`Client::new` takes a user, community or service token; `Client::anonymous()` sends none. Every builder accepts any extra parameter with `.param("key", value)`.

## License

MIT
