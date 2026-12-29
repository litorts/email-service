mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use castbar_email_service::api::router;
use castbar_email_service::crypto::hash_api_key;
use castbar_email_service::store;
use common::{json_body, setup, with_ip, with_untrusted_ip};
use tower::ServiceExt;

#[tokio::test]
async fn health_ok() {
    let (state, _, _dir) = setup().await;
    let app = router(state);
    let res = app
        .oneshot(with_ip(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = json_body(res).await;
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn send_requires_api_key_and_queues() {
    let (state, api_key, _dir) = setup().await;
    let app = router(state.clone());
    let denied = app
        .clone()
        .oneshot(with_ip(
            Request::builder()
                .method("POST")
                .uri("/v1/send")
                .header("content-type", "application/json")
                .header("x-internal-token", "tok")
                .body(Body::from(
                    r#"{"to":["a@example.com"],"subject":"hola","text":"x"}"#,
                ))
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);

    let res = app
        .oneshot(with_ip(
            Request::builder()
                .method("POST")
                .uri("/v1/send")
                .header("content-type", "application/json")
                .header("x-internal-token", "tok")
                .header("x-api-key", api_key)
                .body(Body::from(
                    r#"{"to":["a@example.com"],"subject":"hola","text":"x"}"#,
                ))
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::ACCEPTED);
    let body = json_body(res).await;
    assert_eq!(body["ok"], true);
    assert_eq!(body["status"], "queued");
    assert_eq!(body["sender_key"], "castbar");
    assert_eq!(body["client_name"], "tupegapp");
    assert!(body["event_id"].as_i64().unwrap() > 0);
}

#[tokio::test]
async fn existing_python_api_key_hash_authenticates() {
    let (state, api_key, _dir) = setup().await;
    let hash = hash_api_key(&state.settings.email_encryption_key, &api_key);
    let client = store::get_client_by_hash(&state.db, &hash)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(client.name, "tupegapp");
}

#[tokio::test]
async fn admin_routes_require_internal_token() {
    let (state, _, _dir) = setup().await;
    let app = router(state);
    let res = app
        .oneshot(with_ip(
            Request::builder()
                .uri("/v1/senders")
                .body(Body::empty())
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn untrusted_ip_is_forbidden() {
    let (state, _, _dir) = setup().await;
    let app = router(state);
    let res = app
        .oneshot(with_untrusted_ip(
            Request::builder()
                .uri("/v1/senders")
                .header("x-internal-token", "tok")
                .body(Body::empty())
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn senders_and_templates_roundtrip() {
    let (state, _, _dir) = setup().await;
    let app = router(state);
    let listed = app
        .clone()
        .oneshot(with_ip(
            Request::builder()
                .uri("/v1/senders")
                .header("x-internal-token", "tok")
                .body(Body::empty())
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(listed.status(), StatusCode::OK);
    let senders = json_body(listed).await;
    assert_eq!(senders[0]["key"], "castbar");

    let created = app
        .clone()
        .oneshot(with_ip(
            Request::builder()
                .method("POST")
                .uri("/v1/templates")
                .header("content-type", "application/json")
                .header("x-internal-token", "tok")
                .body(Body::from(
                    r#"{"key":"hola","subject":"Hola {{nombre}}","text":"Hola {{nombre}}"}"#,
                ))
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(created.status(), StatusCode::CREATED);

    let preview = app
        .oneshot(with_ip(
            Request::builder()
                .method("POST")
                .uri("/v1/templates/hola/preview")
                .header("content-type", "application/json")
                .header("x-internal-token", "tok")
                .body(Body::from(r#"{"variables":{"nombre":"Carlos"}}"#))
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(preview.status(), StatusCode::OK);
    let body = json_body(preview).await;
    assert_eq!(body["subject"], "Hola Carlos");
}

#[tokio::test]
async fn send_rejects_invalid_email_and_oversized_text() {
    let (state, api_key, _dir) = setup().await;
    let app = router(state);
    let bad = app
        .clone()
        .oneshot(with_ip(
            Request::builder()
                .method("POST")
                .uri("/v1/send")
                .header("content-type", "application/json")
                .header("x-internal-token", "tok")
                .header("x-api-key", &api_key)
                .body(Body::from(
                    r#"{"to":["not-an-email"],"subject":"hola","text":"x"}"#,
                ))
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(bad.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let huge = "x".repeat(500_001);
    let payload = format!(r#"{{"to":["a@example.com"],"subject":"hola","text":"{huge}"}}"#);
    let oversized = app
        .oneshot(with_ip(
            Request::builder()
                .method("POST")
                .uri("/v1/send")
                .header("content-type", "application/json")
                .header("x-internal-token", "tok")
                .header("x-api-key", api_key)
                .body(Body::from(payload))
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(oversized.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn create_api_key_returns_raw_once() {
    let (state, _, _dir) = setup().await;
    let app = router(state);
    let res = app
        .oneshot(with_ip(
            Request::builder()
                .method("POST")
                .uri("/v1/api-keys")
                .header("content-type", "application/json")
                .header("x-internal-token", "tok")
                .body(Body::from(r#"{"name":"nuevo_cliente"}"#))
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = json_body(res).await;
    assert_eq!(body["name"], "nuevo_cliente");
    assert!(body["api_key"]
        .as_str()
        .unwrap()
        .starts_with("cbmail_live_"));
}

#[tokio::test]
async fn claim_leases_event_so_second_claim_is_empty() {
    let (state, api_key, _dir) = setup().await;
    let app = router(state.clone());
    let res = app
        .oneshot(with_ip(
            Request::builder()
                .method("POST")
                .uri("/v1/send")
                .header("content-type", "application/json")
                .header("x-internal-token", "tok")
                .header("x-api-key", api_key)
                .body(Body::from(
                    r#"{"to":["a@example.com"],"subject":"hola","text":"x"}"#,
                ))
                .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::ACCEPTED);
    let first = store::claim_due_events(&state.db, 5).await.unwrap();
    assert_eq!(first.len(), 1);
    let second = store::claim_due_events(&state.db, 5).await.unwrap();
    assert!(second.is_empty());
}
