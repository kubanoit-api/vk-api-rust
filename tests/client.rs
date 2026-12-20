mod support;

use support::*;
use vk_api_client::{Client, Error, Params};

#[tokio::test]
async fn sends_version_token_and_params_as_form() {
    let (base_url, server) = serve(vec![ok(r#"{"response":[42]}"#)]).await;
    let client = Client::new("secret").unwrap().with_base_url(&base_url);
    let value = client
        .call(
            "users.get",
            &Params::new().list("user_ids", [1, 2]).add("fields", "sex"),
        )
        .await
        .unwrap();
    assert_eq!(value, serde_json::json!([42]));
    let request = &server.await.unwrap()[0];
    assert_eq!(
        request_line(&request.head),
        "POST /method/users.get HTTP/1.1"
    );
    assert!(
        header(&request.head, "content-type")
            .unwrap()
            .starts_with("application/x-www-form-urlencoded")
    );
    assert_eq!(form_value(&request.body, "v").as_deref(), Some("5.199"));
    assert_eq!(
        form_value(&request.body, "access_token").as_deref(),
        Some("secret")
    );
    assert_eq!(
        form_value(&request.body, "user_ids").as_deref(),
        Some("1,2")
    );
    assert_eq!(form_value(&request.body, "fields").as_deref(), Some("sex"));
}

#[tokio::test]
async fn anonymous_client_sends_no_token() {
    let (base_url, server) = serve(vec![ok(r#"{"response":1}"#)]).await;
    Client::anonymous()
        .unwrap()
        .with_base_url(&base_url)
        .with_api_version("5.131")
        .call(
            "utils.resolveScreenName",
            &Params::new().add("screen_name", "durov"),
        )
        .await
        .unwrap();
    let request = &server.await.unwrap()[0];
    assert_eq!(form_value(&request.body, "access_token"), None);
    assert_eq!(form_value(&request.body, "v").as_deref(), Some("5.131"));
}

#[tokio::test]
async fn vk_error_keeps_all_fields() {
    let body = r#"{"error":{"error_code":15,"error_msg":"Access denied","request_params":[{"key":"v","value":"5.199"},{"key":"owner_id","value":"-1"}],"captcha_sid":99,"redirect_uri":"https://m.vk.ru/login"}}"#;
    let (base_url, _server) = serve(vec![ok(body)]).await;
    let error = Client::new("t")
        .unwrap()
        .with_base_url(&base_url)
        .call("wall.post", &Params::new().add("owner_id", -1))
        .await
        .unwrap_err();
    let vk = error.vk_error().unwrap();
    assert_eq!(vk.code, 15);
    assert!(vk.is_access_denied());
    assert_eq!(vk.captcha_sid(), Some(99));
    assert_eq!(vk.redirect_uri(), Some("https://m.vk.ru/login"));
    assert_eq!(vk.request_params().unwrap().len(), 2);
    assert_eq!(error.to_string(), "vk: 15 Access denied");
}

#[tokio::test]
async fn retries_flood_error() {
    let (base_url, server) =
        serve(vec![flood(), flood(), ok(r#"{"response":{"post_id":7}}"#)]).await;
    let value = Client::new("t")
        .unwrap()
        .with_base_url(&base_url)
        .call("wall.post", &Params::new())
        .await
        .unwrap();
    assert_eq!(value["post_id"], 7);
    assert_eq!(server.await.unwrap().len(), 3);
}

#[tokio::test]
async fn gives_up_after_flood_retries() {
    let (base_url, server) = serve(vec![flood(), flood(), flood()]).await;
    let error = Client::new("t")
        .unwrap()
        .with_base_url(&base_url)
        .call("wall.post", &Params::new())
        .await
        .unwrap_err();
    assert!(error.is_flood());
    assert_eq!(server.await.unwrap().len(), 3);
}

#[tokio::test]
async fn non_json_response_is_http_error() {
    let (base_url, _server) = serve(vec![(
        "503 Service Unavailable",
        "<html>busy</html>".to_string(),
    )])
    .await;
    let error = Client::new("t")
        .unwrap()
        .with_base_url(&base_url)
        .call("wall.get", &Params::new())
        .await
        .unwrap_err();
    match error {
        Error::Http { status, body } => {
            assert_eq!(status, 503);
            assert_eq!(body, "non-JSON response");
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[tokio::test]
async fn rejects_invalid_method_names() {
    let (base_url, _server) = serve(vec![]).await;
    let error = Client::new("t")
        .unwrap()
        .with_base_url(&base_url)
        .call("wall.get?x=1", &Params::new())
        .await
        .unwrap_err();
    assert!(matches!(error, Error::InvalidMethod(_)));
}

#[tokio::test]
async fn call_as_deserializes_response() {
    let (base_url, _server) = serve(vec![ok(r#"{"response":{"post_id":5}}"#)]).await;
    let created: vk_api_client::PostCreated = Client::new("t")
        .unwrap()
        .with_base_url(&base_url)
        .call_as("wall.post", &Params::new())
        .await
        .unwrap();
    assert_eq!(created.post_id, 5);
}
