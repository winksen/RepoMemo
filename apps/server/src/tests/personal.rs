// The personal edition's device sign-in (V0.11.253).

use super::*;

fn sign_in(secret: &str, origin: Option<&str>) -> Request<Body> {
    let mut request = Request::builder()
        .method("POST")
        .uri("/v1/local/session")
        .header("content-type", "application/json");
    if let Some(origin) = origin {
        request = request.header("origin", origin);
    }
    request
        .body(Body::from(json!({ "device_secret": secret }).to_string()))
        .unwrap()
}

#[tokio::test]
async fn a_team_server_has_no_device_sign_in() {
    let app = router(ServerConfig::for_test(temp_data_dir("local-team")))
        .await
        .unwrap();
    let response = app.oneshot(sign_in(&"s".repeat(64), None)).await.unwrap();
    assert_eq!(response.status(), 404);
}

#[tokio::test]
async fn the_device_secret_signs_the_owner_in_and_nothing_else_does() {
    let data_dir = temp_data_dir("local-personal");
    std::fs::create_dir_all(data_dir.parent().unwrap()).unwrap();
    let file = data_dir.with_extension("bootstrap");
    let secret = "0123456789abcdef".repeat(4);
    std::fs::write(&file, &secret).unwrap();
    let mut config = ServerConfig::for_test(data_dir);
    config.personal = true;
    config.setup_wizard = false;
    config.bootstrap_secret_file = Some(file);
    let app = router(config).await.unwrap();

    let wrong = app.clone().oneshot(sign_in(&"f".repeat(64), None)).await.unwrap();
    assert_eq!(wrong.status(), 401);
    let browser = app
        .clone()
        .oneshot(sign_in(&secret, Some("https://example.com")))
        .await
        .unwrap();
    assert_eq!(browser.status(), 403, "a web page cannot ask, even with the secret");
    let right = app
        .clone()
        .oneshot(sign_in(&secret, Some("http://tauri.localhost")))
        .await
        .unwrap();
    assert_eq!(right.status(), 200);
    assert!(response_json(right).await["access_token"].is_string());

    // Nobody else can make an account here.
    let register = app
        .clone()
        .oneshot(public_post(
            "/v1/auth/register",
            json!({"email": "other@example.com", "display_name": "Other", "password": "not-a-real-password"}),
        ))
        .await
        .unwrap();
    assert_eq!(register.status(), 403);

    // With the lock on, the secret alone signs nobody in.
    let session = app.clone().oneshot(sign_in(&secret, None)).await.unwrap();
    let token = response_json(session).await["access_token"]
        .as_str()
        .unwrap()
        .to_owned();
    let lock = app
        .clone()
        .oneshot(json_request(
            "PUT",
            "/v1/local/lock",
            &format!("Bearer {token}"),
            json!({ "password": "a long enough passphrase" }),
        ))
        .await
        .unwrap();
    assert_eq!(lock.status(), 200);
    let alone = app.clone().oneshot(sign_in(&secret, None)).await.unwrap();
    assert_eq!(alone.status(), 403);
    let both = app
        .clone()
        .oneshot(public_post(
            "/v1/local/session",
            json!({ "device_secret": secret, "password": "a long enough passphrase" }),
        ))
        .await
        .unwrap();
    assert_eq!(both.status(), 200);

    // Ten tries a minute, the refused ones counted.
    let mut last = 0;
    for _ in 0..10 {
        last = app
            .clone()
            .oneshot(sign_in(&"f".repeat(64), None))
            .await
            .unwrap()
            .status()
            .as_u16();
    }
    assert_eq!(last, 429);
}
