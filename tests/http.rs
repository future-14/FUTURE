use archive::{contact::LIMIT, server::app, site::Site};
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    response::Response,
};
use sqlx::mysql::MySqlPoolOptions;
use tower::ServiceExt;

fn offline(origin: Option<&str>) -> Router {
    let pool = MySqlPoolOptions::new()
        .connect_lazy("mysql://test@127.0.0.1/unused")
        .unwrap();
    app(pool, Site::new(origin).unwrap())
}

async fn get(router: Router, host: &str, path: &str) -> Response {
    router
        .oneshot(
            Request::get(path)
                .header("host", host)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}
async fn text(response: Response) -> String {
    String::from_utf8(
        to_bytes(response.into_body(), 1024 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap()
}
async fn send(router: Router, body: impl Into<Body>, headers: &[(&str, &str)]) -> Response {
    let mut req = Request::post("/api/contact").header("host", "localhost:8787");
    for (key, value) in headers {
        req = req.header(*key, *value);
    }
    router
        .oneshot(req.body(body.into()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn local_robots_and_canonical() {
    let router = offline(None);
    let body = text(get(router.clone(), "127.0.0.1:8787", "/").await).await;
    assert!(body.contains("noindex,nofollow"));
    assert!(!body.contains("rel=\"canonical\""));
    assert!(
        text(get(router.clone(), "localhost", "/robots.txt").await)
            .await
            .contains("Disallow: /")
    );
    assert_eq!(get(router, "localhost", "/sitemap.xml").await.status(), 404);
}

#[tokio::test]
async fn public_origin_seo() {
    let host = "portfolio.example.org";
    let router = offline(Some("https://portfolio.example.org/"));
    let home = text(get(router.clone(), host, "/").await).await;
    assert!(home.contains("rel=\"canonical\" href=\"https://portfolio.example.org/\""));
    assert!(home.contains("https://portfolio.example.org/images/share.png"));
    assert!(home.contains("index,follow,max-image-preview:large"));
    let sitemap = get(router.clone(), host, "/sitemap.xml").await;
    assert!(
        sitemap.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("application/xml")
    );
    assert!(
        text(sitemap)
            .await
            .contains("<loc>https://portfolio.example.org/</loc>")
    );
    assert!(
        text(get(router.clone(), host, "/robots.txt").await)
            .await
            .contains("Sitemap: https://portfolio.example.org/sitemap.xml")
    );
    assert_eq!(get(router, "localhost", "/").await.status(), 403);
}
#[test]
fn rejects_invalid_public_origins() {
    for origin in [
        "http://site.example",
        "https://user@site.example",
        "https://test.example/page",
        "https://site.example/?a=b",
        "https://site.example/#bad",
        "https://",
        "invalid",
        "https://localhost",
    ] {
        assert!(Site::new(Some(origin)).is_err(), "{origin}");
    }
}
#[tokio::test]
async fn structured_data_and_projects_are_in_html() {
    let page = text(get(offline(None), "localhost", "/").await).await;
    let json = page
        .split_once("<script type=\"application/ld+json\">")
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0;
    let profile: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_eq!(profile["@type"], "ProfilePage");
    assert_eq!(profile["mainEntity"]["name"], "Bhabishya Regmi");
    assert_eq!(profile["mainEntity"]["alternateName"], "FUTURE");
    let catalog: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../projects/catalog.json")).unwrap();
    assert_eq!(
        profile["mainEntity"]["sameAs"][0],
        "https://github.com/future-14"
    );
    assert_eq!(
        page.matches(
            r#"href="https://github.com/future-14" target="_blank" rel="noopener noreferrer""#
        )
        .count(),
        2 + page.matches("<article ").count()
    );
    assert_eq!(page.matches("<h1 ").count(), 1);
    assert!(page.contains("<h3>NodeEye</h3>"));
    assert_eq!(page.matches("href=\"#projects\">Project</a>").count(), 2);
    assert!(page.contains("View Project</span>"));
    assert!(!page.contains("<!-- PROJECT_CARDS -->"));
    assert!(page.matches("<article ").count() >= catalog.len());
    assert_eq!(
        profile["mainEntity"]["sameAs"][1],
        "https://www.linkedin.com/in/bhabishya-regmi-bb6178229/"
    );
    assert_eq!(page.matches(r#"href="https://www.linkedin.com/in/bhabishya-regmi-bb6178229/" target="_blank" rel="noopener noreferrer""#).count(),2);
}

#[tokio::test]
async fn welcome_skills_and_live_cards() {
    let router = offline(None);
    let page = text(get(router.clone(), "localhost", "/").await).await;
    assert!(page.find("Scan Profile").unwrap() < page.find("<header").unwrap());
    for skill in ["HTML", "CSS"] {
        assert!(page.contains(&format!(">{skill}</li>")));
        assert!(page.contains(&format!(">{skill}</div>")));
    }
    assert!(page.contains(">AWS</div>") && !page.contains("AWS EC2"));
    let cards = text(get(router, "localhost", "/api/projects").await).await;
    assert!(cards.contains("NodeEye") && page.contains(&cards));
}

#[tokio::test]
async fn profile_and_scan_are_in_the_served_page() {
    let router = offline(None);
    let page = text(get(router.clone(), "localhost", "/").await).await;
    let (intro, body) = page
        .split_once(r#"<script src="/js/scan.js"></script>"#)
        .unwrap();
    assert!(intro.contains("<strong>FUTURE</strong>"));
    assert!(intro.contains("<p>CYBERSECURITY STUDENT</p>"));
    assert!(body.contains("<header"));
    assert!(body.contains(r#"<h2 id="profile-heading">FUTURE</h2>"#));
    assert!(body.contains(r#"<p class="profession">CYBERSECURITY STUDENT</p>"#));
    let bio = body
        .split_once("class=\"block hello\"")
        .unwrap()
        .1
        .split_once("class=\"profile-links\"")
        .unwrap()
        .0;
    for term in [
        "Herald College Kathmandu",
        "University of Wolverhampton",
        "SIEM",
        "Wazuh",
        "Snort",
        "VPNs",
        "ISO 27001",
        "NIST CSF",
        "SOC 2",
        "security automation",
    ] {
        assert!(bio.contains(term), "Missing {term}");
    }
    assert!(!bio.contains("Rust"));
    assert_eq!(get(router, "localhost", "/js/scan.js").await.status(), 200);
}

#[tokio::test]
async fn private_paths_are_not_public() {
    let router = offline(None);
    for path in [
        "/.env",
        "/Cargo.toml",
        "/database/schema.sql",
        "/src/main.rs",
        "/.git/config",
        "/api/inquiries",
        "/phpmyadmin",
        "/scripts/setup-database.ps1",
        "/projects/catalog.json",
        "/projects/README.md",
        "/projects/nodeeye/src/main.rs",
        "/templates/nodeeye.html",
        "/inbox",
        "/admin",
    ] {
        assert_eq!(
            get(router.clone(), "localhost", path).await.status(),
            404,
            "{path}"
        );
    }
}

#[tokio::test]
async fn only_expected_host_and_origin() {
    assert_eq!(
        get(offline(None), "some.other.example", "/").await.status(),
        403
    );
    for (header, value) in [
        ("origin", "null"),
        ("origin", "https://other.example"),
        ("sec-fetch-site", "cross-site"),
        ("sec-fetch-site", "same-site"),
    ] {
        let r = send(
            offline(None),
            "{}",
            &[(header, value), ("content-type", "application/json")],
        )
        .await;
        assert_eq!(r.status(), 403);
        assert!(!r.headers().contains_key("access-control-allow-origin"));
    }
}
#[tokio::test]
async fn methods_are_limited() {
    for method in ["GET", "PUT", "PATCH", "DELETE", "OPTIONS"] {
        let req = Request::builder()
            .method(method)
            .uri("/api/contact")
            .header("host", "localhost")
            .body(Body::empty())
            .unwrap();
        let res = offline(None).oneshot(req).await.unwrap();
        assert_eq!(res.status(), 405);
    }
}
#[tokio::test]
async fn security_headers_cover_errors_too() {
    for path in ["/", "/api/health", "/missing", "/css/style.css"] {
        let r = get(offline(None), "localhost", path).await;
        let h = r.headers();
        assert_eq!(h["x-content-type-options"], "nosniff");
        assert_eq!(h["x-frame-options"], "DENY");
        assert_eq!(h["referrer-policy"], "no-referrer");
        assert!(
            h["permissions-policy"]
                .to_str()
                .unwrap()
                .contains("camera=()")
        );
        let csp = h["content-security-policy"].to_str().unwrap();
        for directive in [
            "default-src 'self'",
            "object-src 'none'",
            "frame-ancestors 'none'",
            "base-uri 'none'",
            "form-action 'self'",
        ] {
            assert!(csp.contains(directive));
        }
        assert!(!csp.contains("unsafe-"));
    }
}
#[tokio::test]
async fn content_type_and_body_limits() {
    for kind in [
        "text/plain",
        "application/x-www-form-urlencoded",
        "multipart/form-data",
        "application/json-extra",
    ] {
        assert_eq!(
            send(offline(None), "{}", &[("content-type", kind)])
                .await
                .status(),
            415
        );
    }
    let headers = [
        ("content-type", "application/json; charset=utf-8"),
        ("origin", "http://localhost:8787"),
    ];
    assert_eq!(
        send(offline(None), vec![b'a'; LIMIT + 1], &headers)
            .await
            .status(),
        413
    );
    assert_eq!(
        send(offline(None), "not JSON", &headers).await.status(),
        400
    );
}

#[tokio::test]
async fn invalid_input_is_never_echoed() {
    let res = send(
        offline(None),
        r#"{"name":"Local","email":"private@domain.test","message":"short","consent":true}"#,
        &[("content-type", "application/json")],
    )
    .await;
    assert_eq!(res.status(), 422);
    assert_eq!(res.headers()["cache-control"], "no-store");
    assert!(!text(res).await.contains("private@domain.test"));
}
#[tokio::test]
async fn storage_failure_returns_safe_error() {
    let pool = MySqlPoolOptions::new()
        .connect_lazy("mysql://test@127.0.0.1/unused")
        .unwrap();
    pool.close().await;
    let res=send(app(pool,Site::new(None).unwrap()),r#"{"name":"Local","email":"private@domain.test","message":"Hello, this is an inquiry","consent":true}"#,&[("content-type","application/json")]).await;
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    let msg = text(res).await;
    assert!(!msg.contains("private@domain.test") && !msg.contains("pool"));
}
#[tokio::test]
async fn local_assets_and_nav_are_complete() {
    let router = offline(None);
    let home = text(get(router.clone(), "localhost", "/").await).await;
    for attr in ["href=\"", "src=\""] {
        for part in home.split(attr).skip(1) {
            let url = part.split('"').next().unwrap();
            if url.starts_with('/') {
                assert_eq!(
                    get(router.clone(), "localhost", url).await.status(),
                    200,
                    "{url}"
                );
            } else if let Some(id) = url.strip_prefix('#') {
                assert!(home.contains(&format!("id=\"{id}\"")), "{id}");
            }
        }
    }
}

#[tokio::test]
async fn social_links_are_svg_only() {
    let html = text(get(offline(None), "localhost", "/").await).await;
    assert!(!html.contains("@future-14"));
    let links: Vec<_> = html.split("aria-label=\"LinkedIn\"").skip(1).collect();
    assert_eq!(links.len(), 2);
    for link in links {
        assert!(link.contains("linkedin.svg"));
        assert!(link.split_once("</a>").unwrap().0.ends_with("alt=\"\">"));
    }
    let icons: Vec<_> = html.split("aria-label=\"GitHub\"").skip(1).collect();
    assert_eq!(icons.len(), 2 + html.matches("<article ").count());
    for icon in icons {
        let contents = icon
            .split_once('>')
            .unwrap()
            .1
            .split_once("</a>")
            .unwrap()
            .0;
        assert!(contents.starts_with("<img src=\"/images/github.svg\""));
        assert_eq!(contents.matches('>').count(), 1);
        assert!(contents.ends_with('>'));
    }
}

#[tokio::test]
async fn private_api_and_error_responses_never_cached() {
    for path in [
        "/api/health",
        "/api/contact",
        "/missing",
        "/js/.env",
        "/css/style.css.bak",
        "/images/.hidden.svg",
        "/fonts/private.txt",
    ] {
        let r = get(offline(None), "localhost", path).await;
        if path.starts_with("/api/") {
            assert_ne!(r.status(), 404);
        } else {
            assert_eq!(r.status(), 404);
        }
        assert_eq!(r.headers()["cache-control"], "no-store");
        assert!(!r.headers().contains_key("set-cookie"));
    }
}

#[tokio::test]
async fn rejects_conflicting_headers_and_query_parameters() {
    let ct = ("content-type", "application/json");
    for (pairs, status) in [
        (vec![ct, ct], 400),
        (
            vec![
                ct,
                ("origin", "http://localhost:8787"),
                ("origin", "https://other.example"),
            ],
            403,
        ),
        (vec![ct, ("content-encoding", "gzip")], 415),
    ] {
        assert_eq!(send(offline(None), "{}", &pairs).await.status(), status);
    }
    let request = Request::post("/api/contact?extra=value")
        .header("host", "localhost")
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .unwrap();
    assert_eq!(offline(None).oneshot(request).await.unwrap().status(), 400);
}

#[tokio::test]
async fn attempt_limit_also_counts_invalid_requests() {
    let router = offline(None);
    for _ in 0..120 {
        assert_eq!(send(router.clone(), "", &[]).await.status(), 415);
    }
    assert_eq!(send(router.clone(), "", &[]).await.status(), 429);
    assert_eq!(get(router, "localhost", "/").await.status(), 200);
}
