use crate::contact::{self, LIMIT, Reply};
use crate::site::Site;
use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header::CONTENT_TYPE},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use sqlx::MySqlPool;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tower_http::{services::ServeDir, timeout::TimeoutLayer};

impl IntoResponse for Reply {
    fn into_response(self) -> Response {
        (StatusCode::from_u16(self.status).unwrap(), Json(self)).into_response()
    }
}

#[derive(Clone)]
struct Contact {
    db: MySqlPool,
    window: Arc<Mutex<(Instant, u32)>>,
}

async fn contact(State(state): State<Contact>, request: Request<Body>) -> Reply {
    // Cap all attempts before reading bodies or opening transactions.
    {
        let mut window = state.window.lock().unwrap_or_else(|e| e.into_inner());
        if window.0.elapsed() >= Duration::from_secs(60) {
            *window = (Instant::now(), 0);
        }
        if window.1 >= 120 {
            return Reply::new(429, "Please wait a minute before trying again.");
        }
        window.1 += 1;
    }
    let headers = request.headers();
    if request.uri().query().is_some() || headers.get_all(CONTENT_TYPE).iter().count() > 1 {
        return Reply::new(400, "Expected a single JSON request body.");
    }
    if headers.contains_key("content-encoding") {
        return Reply::new(415, "Expected uncompressed JSON.");
    }
    if headers
        .get("sec-fetch-site")
        .is_some_and(|site| site != "same-origin")
    {
        return Reply::new(403, "Same-origin requests only.");
    }
    let json = request
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.split(';').next())
        .is_some_and(|s| s.trim().eq_ignore_ascii_case("application/json"));
    if !json {
        return Reply::new(415, "Expected JSON.");
    }
    let Ok(body) = to_bytes(request.into_body(), LIMIT).await else {
        return Reply::new(413, "Message too large.");
    };
    let data = match contact::validate(&body) {
        Ok(data) => data,
        Err(err) => return err,
    };
    Reply::stored(crate::database::submit(&state.db, &data).await.ok())
}

async fn headers(State(site): State<Site>, req: Request, next: Next) -> Response {
    let path = req.uri().path();
    let api = path.starts_with("/api/");
    let mut res = if !site.allows(req.headers()) {
        Reply::new(403, "Unrecognized host or origin.").into_response()
    } else if path.contains('%')
        || path.contains("/.")
        || path.contains('\\')
        || (path.starts_with("/images/")
            && ![".svg", ".png", ".webp"]
                .iter()
                .any(|ext| path.ends_with(ext)))
        || (path.starts_with("/fonts/") && !path.ends_with(".woff2"))
        || (path.starts_with("/css/") && !path.ends_with(".css"))
        || (path.starts_with("/js/") && !path.ends_with(".js"))
    {
        StatusCode::NOT_FOUND.into_response()
    } else {
        next.run(req).await
    };
    let cache = if api || !res.status().is_success() {
        "no-store"
    } else {
        "no-cache"
    };
    let h = res.headers_mut();
    h.insert("cache-control", HeaderValue::from_static(cache));
    h.insert("vary", HeaderValue::from_static("Origin, Sec-Fetch-Site"));
    h.insert(
        "content-security-policy",
        HeaderValue::from_static(include_str!("csp.txt").trim()),
    );
    h.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    h.insert(
        "cross-origin-opener-policy",
        HeaderValue::from_static("same-origin"),
    );
    h.insert(
        "cross-origin-resource-policy",
        HeaderValue::from_static("same-origin"),
    );
    h.insert(
        "cross-origin-embedder-policy",
        HeaderValue::from_static("require-corp"),
    );
    h.insert("origin-agent-cluster", HeaderValue::from_static("?1"));
    h.insert(
        "x-permitted-cross-domain-policies",
        HeaderValue::from_static("none"),
    );
    h.insert("x-dns-prefetch-control", HeaderValue::from_static("off"));
    h.insert(
        "permissions-policy",
        HeaderValue::from_static(include_str!("permissions-policy.txt").trim()),
    );
    res
}

pub fn app(db: MySqlPool, site: Site) -> Router {
    Router::new()
        .route("/api/contact", post(contact))
        .route(
            "/api/health",
            get(|| async { Json(serde_json::json!({"status":"ok"})) }),
        )
        .with_state(Contact {
            db,
            window: Arc::new(Mutex::new((Instant::now(), 0))),
        })
        .merge(site.routes())
        .nest_service("/images", ServeDir::new("public/images"))
        .nest_service("/css", ServeDir::new("public/css"))
        .nest_service("/js", ServeDir::new("public/js"))
        .nest_service("/fonts", ServeDir::new("public/fonts"))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(12),
        ))
        .layer(middleware::from_fn_with_state(site, headers))
}
