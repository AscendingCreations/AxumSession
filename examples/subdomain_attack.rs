use axum::{body::Body, http::Request, routing::get, Router};
use axum_session::{Session, SessionConfig, SessionLayer, SessionNullPool, SessionStore};
use tower::ServiceExt;

// This Example is to ensure Cross subdomain attacks are not working.
async fn greet(session: Session<SessionNullPool>) -> String {
    let count: usize = session.get("count").unwrap_or(0);
    session.set("count", count + 1);
    format!(
        "session_id={} count={}",
        session.get_session_id(),
        count + 1
    )
}

#[tokio::main]
async fn main() {
    let config = SessionConfig::default()
        .with_prefix_with_host(true)
        .with_secure(true)
        .with_cookie_domain("127.0.0.1");
    let store = SessionStore::<SessionNullPool>::new(None, config)
        .await
        .unwrap();
    let app = Router::new()
        .route("/greet", get(greet))
        .layer(SessionLayer::new(store));

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/greet")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let set_cookie: Vec<String> = res
        .headers()
        .get_all("set-cookie")
        .iter()
        .map(|v| v.to_str().unwrap().to_string())
        .collect();

    // second visit with a known session id.
    let mut req = Request::builder()
        .uri("/greet")
        .body(Body::empty())
        .unwrap();

    let headers = req.headers_mut();

    for (head_name, head_value) in res.headers() {
        headers.insert(head_name, head_value.to_owned());
    }

    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    println!("first_visit body={:?}", String::from_utf8_lossy(&body));
    println!("first_visit set-cookie={:?}", set_cookie);

    let res = app.clone().oneshot(req).await.unwrap();
    let set_cookie: Vec<String> = res
        .headers()
        .get_all("set-cookie")
        .iter()
        .map(|v| v.to_str().unwrap().to_string())
        .collect();
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    println!("second_visit set-cookie={:?}", set_cookie);
    println!("second_visit body={:?}", String::from_utf8_lossy(&body));

    let req = Request::builder()
        .uri("/greet")
        .header("cookie", "session=attacker-fixed-session-id; store=true")
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    let set_cookie: Vec<String> = res
        .headers()
        .get_all("set-cookie")
        .iter()
        .map(|v| v.to_str().unwrap().to_string())
        .collect();
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    println!("subdomain_fixed_cookie_again set-cookie={:?}", set_cookie);
    println!(
        "subdomain_fixed_cookie_again body={:?}",
        String::from_utf8_lossy(&body)
    );
}
