mod support;

use support::*;
use vk_api_client::{Client, Params};

fn fixture(path: &str) -> String {
    std::fs::read_to_string(format!("tests/fixtures/{path}")).unwrap()
}

fn wrap_response(inner: &str) -> (&'static str, String) {
    ok(&format!(r#"{{"response":{inner}}}"#))
}

#[tokio::test]
async fn execute_batches_calls() {
    let (base_url, server) = serve(vec![ok(
        r#"{"response":[{"id":1},{"count":2,"items":[]}]}"#,
    )])
    .await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    let result = client
        .execute(&[
            ("users.get", &Params::new().list("user_ids", [1, 2])),
            (
                "wall.get",
                &Params::new().add("owner_id", -1).add("count", 2),
            ),
        ])
        .await
        .unwrap();
    assert_eq!(result[0]["id"], 1);
    assert_eq!(result[1]["count"], 2);
    let request = &server.await.unwrap()[0];
    assert_eq!(request_line(&request.head), "POST /method/execute HTTP/1.1");
    let code = form_value(&request.body, "code").unwrap();
    assert_eq!(
        code,
        r#"var r0 = API.users.get({"user_ids":"1,2"}); var r1 = API.wall.get({"count":"2","owner_id":"-1"}); return [r0,r1];"#
    );
}

#[tokio::test]
async fn execute_rejects_more_than_25_calls() {
    let calls: Vec<(&str, Params)> = (0..26).map(|_| ("users.get", Params::new())).collect();
    let refs: Vec<(&str, &Params)> = calls.iter().map(|(m, p)| (*m, p)).collect();
    let error = Client::new("t").unwrap().execute(&refs).await.unwrap_err();
    assert!(matches!(error, vk_api_client::Error::InvalidMethod(_)));
}

#[tokio::test]
async fn uploads_file_without_token() {
    let (base_url, server) = serve(vec![ok(
        r#"{"server":123,"photo":"[{\"photo_id\":\"abc\"}]","hash":"h1"}"#,
    )])
    .await;
    let client = Client::new("secret").unwrap().with_base_url(&base_url);
    let upload_url = format!("{base_url}/upload");
    let value = client
        .upload(
            vk_api_client::UploadBytes::new(&upload_url, "photo", "cat.jpg", b"\xff\xd8binary")
                .with_mime(Some("image/jpeg")),
        )
        .await
        .unwrap();
    assert_eq!(value["hash"], "h1");
    let request = &server.await.unwrap()[0];
    assert_eq!(request_line(&request.head), "POST /upload HTTP/1.1");
    let content_type = header(&request.head, "content-type").unwrap();
    assert!(content_type.starts_with("multipart/form-data; boundary="));
    assert!(
        request
            .body
            .contains("name=\"photo\"; filename=\"cat.jpg\"")
    );
    assert!(request.body.contains("Content-Type: image/jpeg"));
    assert!(request.body.contains("binary"));
    assert!(!request.head.contains("secret"));
    assert!(!request.body.contains("secret"));
}

#[tokio::test]
async fn upload_rejects_non_json_answer() {
    let (base_url, _server) = serve(vec![("200 OK", "<html>ok</html>".to_string())]).await;
    let client = Client::new("secret").unwrap().with_base_url(&base_url);
    let upload_url = format!("{base_url}/upload");
    let error = client
        .upload(vk_api_client::UploadBytes::new(
            &upload_url,
            "photo",
            "a.png",
            b"x",
        ))
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        vk_api_client::Error::Http { status: 200, .. }
    ));
}

#[tokio::test]
async fn groups_get_by_id_decodes() {
    let (base_url, server) = serve(vec![wrap_response(&fixture("groups.json"))]).await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    let groups = client
        .groups()
        .get_by_id(["apiclub", "1"])
        .fields(["members_count", "status"])
        .send_groups()
        .await
        .unwrap();
    assert_eq!(groups[0].id, 1);
    assert_eq!(groups[0].screen_name.as_deref(), Some("apiclub"));
    assert_eq!(groups[0].members_count, Some(1261941));
    assert_eq!(groups[0].verified, Some(1));
    assert_eq!(groups[0].extra["city"]["title"], "Moscow");
    let request = &server.await.unwrap()[0];
    assert_eq!(
        form_value(&request.body, "group_ids").as_deref(),
        Some("apiclub,1")
    );
    assert_eq!(
        form_value(&request.body, "fields").as_deref(),
        Some("members_count,status")
    );
}

#[tokio::test]
async fn wall_get_decodes_feed_and_posts() {
    let (base_url, server) = serve(vec![
        wrap_response(&fixture("wall.json")),
        wrap_response(r#"[{"id":101,"owner_id":-1,"text":"hello"}]"#),
    ])
    .await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    let feed = client
        .wall()
        .get(-1)
        .count(2)
        .filter("all")
        .extended(true)
        .send_feed()
        .await
        .unwrap();
    assert_eq!(feed.count, 1234);
    assert_eq!(feed.items.len(), 1);
    let post = &feed.items[0];
    assert_eq!(post.id, 101);
    assert_eq!(post.likes.as_ref().unwrap().count, 55);
    assert_eq!(post.copy_history.as_ref().unwrap()[0].id, 9);
    assert_eq!(feed.profiles[0].id, 2);

    let posts = client
        .wall()
        .get_by_id(["-1_101"])
        .extended(false)
        .send_posts()
        .await
        .unwrap();
    assert_eq!(posts[0].text.as_deref(), Some("hello"));
    let requests = server.await.unwrap();
    assert_eq!(
        form_value(&requests[0].body, "owner_id").as_deref(),
        Some("-1")
    );
    assert_eq!(
        form_value(&requests[0].body, "extended").as_deref(),
        Some("1")
    );
    assert_eq!(target(&requests[1].head), "/method/wall.getById");
}

#[tokio::test]
async fn wall_get_uses_domain_for_short_names() {
    let (base_url, server) = serve(vec![wrap_response(r#"{"count":0,"items":[]}"#)]).await;
    Client::new("t")
        .unwrap()
        .with_base_url(&base_url)
        .wall()
        .get("apiclub")
        .send_feed()
        .await
        .unwrap();
    let request = &server.await.unwrap()[0];
    assert_eq!(
        form_value(&request.body, "domain").as_deref(),
        Some("apiclub")
    );
    assert_eq!(form_value(&request.body, "owner_id"), None);
}

#[tokio::test]
async fn wall_post_sends_flags_and_decodes() {
    let (base_url, server) = serve(vec![ok(r#"{"response":{"post_id":314}}"#)]).await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    let created = client
        .wall()
        .post(-123)
        .message("hi")
        .attachments(["photo-123_456"])
        .on_behalf_of_group(true)
        .signed(false)
        .link_title("VK")
        .send_post()
        .await
        .unwrap();
    assert_eq!(created.post_id, 314);
    let request = &server.await.unwrap()[0];
    assert_eq!(
        request_line(&request.head),
        "POST /method/wall.post HTTP/1.1"
    );
    assert_eq!(
        form_value(&request.body, "from_group").as_deref(),
        Some("1")
    );
    assert_eq!(form_value(&request.body, "signed").as_deref(), Some("0"));
    assert_eq!(
        form_value(&request.body, "attachments").as_deref(),
        Some("photo-123_456")
    );
    assert_eq!(
        form_value(&request.body, "link_title").as_deref(),
        Some("VK")
    );
}

#[tokio::test]
async fn wall_edit_and_mutations_report_ok() {
    let (base_url, server) = serve(vec![ok(r#"{"response":1}"#), ok(r#"{"response":1}"#)]).await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    assert!(
        client
            .wall()
            .edit(-1, 5)
            .message("new")
            .close_comments(true)
            .send_ok()
            .await
            .unwrap()
    );
    assert!(client.wall().delete_comment(-1, 5, 9).await.unwrap());
    let requests = server.await.unwrap();
    assert_eq!(target(&requests[0].head), "/method/wall.edit");
    assert_eq!(
        form_value(&requests[0].body, "close_comments").as_deref(),
        Some("1")
    );
    assert_eq!(target(&requests[1].head), "/method/wall.deleteComment");
    assert_eq!(
        form_value(&requests[1].body, "comment_id").as_deref(),
        Some("9")
    );
}

#[tokio::test]
async fn messages_send_and_history() {
    let (base_url, server) = serve(vec![
        ok(r#"{"response":{"peer_id":2000000001,"message_id":7,"cmid":7,"conversation_message_id":3}}"#),
        wrap_response(&fixture("messages.json")),
    ])
    .await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    let sent = client
        .messages()
        .send(2000000001)
        .message("hi")
        .reply_to(5)
        .disable_mentions(true)
        .send_message()
        .await
        .unwrap();
    assert_eq!(sent.cmid, Some(7));
    let feed = client
        .messages()
        .history(2000000001)
        .count(2)
        .extended(true)
        .send_feed()
        .await
        .unwrap();
    assert_eq!(feed.items.len(), 1);
    assert_eq!(
        feed.items[0]
            .reply_message
            .as_ref()
            .unwrap()
            .text
            .as_deref(),
        Some("orig")
    );
    assert_eq!(feed.profiles[0].display_name(), "Ivan Petrov");
    let requests = server.await.unwrap();
    assert_eq!(
        form_value(&requests[0].body, "reply_to").as_deref(),
        Some("5")
    );
    assert_eq!(
        form_value(&requests[1].body, "peer_id").as_deref(),
        Some("2000000001")
    );
}

#[tokio::test]
async fn photo_attachment_and_largest_size() {
    let value: serde_json::Value = serde_json::from_str(&fixture("photos.json")).unwrap();
    let photos: Vec<vk_api_client::Photo> = serde_json::from_value(value).unwrap();
    let photo = &photos[0];
    assert_eq!(photo.attachment().as_deref(), Some("photo-123_456789"));
    assert_eq!(
        photo.largest().unwrap().url.as_deref(),
        Some("https://sun2/big.jpg")
    );
}

#[tokio::test]
async fn upload_wall_photo_runs_full_flow() {
    let (base_url, server) = serve(vec![
        ok(r#"{"response":{"upload_url":"{BASE}/upload","album_id":-14,"user_id":1}}"#),
        ok(r#"{"server":55,"photo":"[{}]","hash":"abc"}"#),
        wrap_response(&fixture("photos.json")),
    ])
    .await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    let photos = client
        .photos()
        .upload_wall_photo(
            123,
            "pic.jpg",
            b"\xff\xd8data",
            Some("image/jpeg"),
            Some("cap"),
        )
        .await
        .unwrap();
    assert_eq!(photos.len(), 1);
    let requests = server.await.unwrap();
    assert_eq!(
        form_value(&requests[0].body, "group_id").as_deref(),
        Some("123")
    );
    assert!(
        requests[1]
            .body
            .contains("name=\"photo\"; filename=\"pic.jpg\"")
    );
    assert_eq!(
        form_value(&requests[2].body, "photo").as_deref(),
        Some("[{}]")
    );
    assert_eq!(
        form_value(&requests[2].body, "server").as_deref(),
        Some("55")
    );
    assert_eq!(
        form_value(&requests[2].body, "caption").as_deref(),
        Some("cap")
    );
}

#[tokio::test]
async fn likes_and_users() {
    let (base_url, server) = serve(vec![
        ok(r#"{"response":{"likes":10}}"#),
        wrap_response(
            r#"[{"id":1,"first_name":"Pavel","last_name":"Durov","deactivated":"deleted"}]"#,
        ),
    ])
    .await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    let likes = client.likes().add("post", -1, 5).await.unwrap();
    assert_eq!(likes.likes, 10);
    let users = client
        .users()
        .get([1])
        .fields(["sex"])
        .send_users()
        .await
        .unwrap();
    assert_eq!(users[0].display_name(), "Pavel Durov");
    assert_eq!(users[0].deactivated.as_deref(), Some("deleted"));
    let requests = server.await.unwrap();
    assert_eq!(
        form_value(&requests[0].body, "type").as_deref(),
        Some("post")
    );
    assert_eq!(
        form_value(&requests[1].body, "fields").as_deref(),
        Some("sex")
    );
}

#[tokio::test]
async fn groups_token_permissions_and_online_status() {
    let (base_url, _server) = serve(vec![
        ok(r#"{"response":{"mask":1234,"permissions":[{"name":"wall","setting":1}]}}"#),
        ok(r#"{"response":{"status":"online","minutes":0}}"#),
    ])
    .await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    let permissions = client.groups().token_permissions().await.unwrap();
    assert_eq!(permissions.mask, 1234);
    let status = client.groups().online_status(1).await.unwrap();
    assert_eq!(status.status.as_deref(), Some("online"));
}

#[tokio::test]
async fn groups_get_by_id_accepts_object_shape() {
    let (base_url, _server) = serve(vec![wrap_response(
        r#"{"groups":[{"id":9,"name":"X","is_closed":false}],"profiles":[]}"#,
    )])
    .await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    let groups = client.groups().get_by_id([9]).send_groups().await.unwrap();
    assert_eq!(groups[0].id, 9);
    assert_eq!(groups[0].is_closed, Some(false));
}

#[tokio::test]
async fn users_lenient_booleans() {
    let (base_url, _server) = serve(vec![wrap_response(
        r#"[{"id":1,"first_name":"A","is_closed":false},{"id":2,"is_closed":1}]"#,
    )])
    .await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    let users = client.users().get([1, 2]).send_users().await.unwrap();
    assert_eq!(users[0].is_closed, Some(false));
    assert_eq!(users[1].is_closed, Some(true));
}

#[tokio::test]
async fn groups_members_accept_plain_ids() {
    let (base_url, _server) =
        serve(vec![wrap_response(r#"{"count":2,"items":[113841074,7]}"#)]).await;
    let client = Client::new("t").unwrap().with_base_url(&base_url);
    let feed = client
        .groups()
        .members(1)
        .count(2)
        .send_feed()
        .await
        .unwrap();
    assert_eq!(feed.items[0].id, 113841074);
    assert_eq!(feed.items[1].id, 7);
    assert_eq!(feed.items[0].role, None);
}
