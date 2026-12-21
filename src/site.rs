use axum::{
    Router,
    http::{HeaderMap, StatusCode, Uri, header::CONTENT_TYPE},
    response::{Html, IntoResponse, Redirect},
    routing::get,
};
use std::sync::Arc;

/// All absolute links are derived from trusted configuration, never request headers.
#[derive(Clone)]
pub struct Site {
    origin: Option<String>,
    cards: Arc<crate::projects::Feed>,
}

impl Site {
    pub fn new(value: Option<&str>) -> Result<Self, Box<dyn std::error::Error>> {
        let cards = crate::projects::Feed::new()?.into();
        let Some(value) = value else {
            return Ok(Self {
                origin: None,
                cards,
            });
        };
        let bad = "PUBLIC_ORIGIN must be an HTTPS origin with no credentials, path or query";
        let uri: Uri = value.parse().map_err(|_| bad)?;
        let host = uri.host().ok_or(bad)?;
        let authority = uri.authority().ok_or(bad)?;
        if uri.scheme_str() != Some("https")
            || uri.path() != "/"
            || uri.query().is_some()
            || value.contains('#')
            || authority.as_str().contains('@')
            || !host.contains('.')
            || !host
                .split('.')
                .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
            || authority.as_str() != host && authority.port_u16().is_none()
        {
            return Err(bad.into());
        }
        Ok(Self {
            origin: Some(format!("https://{authority}")),
            cards,
        })
    }

    pub fn allows(&self, headers: &HeaderMap) -> bool {
        if headers.get_all("host").iter().count() != 1
            || headers.get_all("origin").iter().count() > 1
        {
            return false;
        }
        let Some(host) = headers.get("host").and_then(|h| h.to_str().ok()) else {
            return false;
        };
        let expected = match &self.origin {
            Some(base) if base.strip_prefix("https://") == Some(host) => base.clone(),
            Some(_) => return false,
            None => {
                let Ok(authority) = host.parse::<axum::http::uri::Authority>() else {
                    return false;
                };
                if !matches!(authority.host(), "127.0.0.1" | "localhost" | "[::1]")
                    || host.contains('@')
                {
                    return false;
                }
                format!("http://{host}")
            }
        };
        headers
            .get("origin")
            .is_none_or(|origin| origin == expected.as_str())
    }

    pub fn routes(&self) -> Router {
        let (meta, robots, sitemap) = if let Some(origin) = &self.origin {
            (
                format!(
                    r#"<link rel="canonical" href="{origin}/">
  <meta property="og:url" content="{origin}/">
  <meta property="og:image" content="{origin}/images/share.png">
  <meta name="twitter:image" content="{origin}/images/share.png">"#
                ),
                format!(
                    "User-agent: *\nAllow: /\nDisallow: /api/\nSitemap: {origin}/sitemap.xml\n"
                ),
                Some(format!(
                    r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>{origin}/</loc></url></urlset>"#
                )),
            )
        } else {
            (String::new(), "User-agent: *\nDisallow: /\n".into(), None)
        };
        let mut html = include_str!("../public/index.html").replace("<!-- URL_META -->", &meta);
        if self.origin.is_none() {
            html = html.replace("index,follow,max-image-preview:large", "noindex,nofollow");
        }
        let html: Arc<str> = html.into();
        let home = self.cards.clone();
        let feed = self.cards.clone();
        Router::new()
            .route(
                "/",
                get(move || async move {
                    Html(html.replace("<!-- PROJECT_CARDS -->", &home.cards().await))
                }),
            )
            .route(
                "/api/projects",
                get(move || async move { Html(feed.cards().await) }),
            )
            .route("/index.html", get(|| async { Redirect::permanent("/") }))
            .route("/robots.txt", get(move || async move { robots }))
            .route(
                "/sitemap.xml",
                get(move || async move {
                    match sitemap {
                        Some(xml) => ([(CONTENT_TYPE, "application/xml; charset=utf-8")], xml)
                            .into_response(),
                        None => StatusCode::NOT_FOUND.into_response(),
                    }
                }),
            )
    }
}
