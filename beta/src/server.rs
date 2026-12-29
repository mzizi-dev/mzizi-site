//! The HTTP server: axum on tokio, answering from the pages rendered at start.
//!
//! `GET` and `HEAD` only. Pages live at paths without a trailing slash, as on mzizi.dev, and a
//! path with one is redirected. `/search?q=` is answered here, from the rendered pages, and so
//! is the components page's filter box (`/components?q=&type=`).
//! `/healthz` answers `ok` for the container's health check. Every response says it is not for
//! search engines (`X-Robots-Tag`), and pages carry a strict Content Security Policy: there is no
//! script anywhere on the site, and the only other origins are mzizi.dev's web fonts.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderValue, Method, StatusCode, Uri, header};
use axum::response::Response;

use crate::site::{Asset, Rendered};

/// What the server holds: the rendered site and the suites' logs, by served path.
pub struct Served {
    /// The rendered site.
    pub site: Rendered,
    /// `/logs/<name>.txt` to the log's text.
    pub logs: BTreeMap<String, Vec<u8>>,
}

// mzizi.dev's pages paint samples, bars and type specimens through style attributes
// (`--swatch`, `--w`, `--r`, font sizes), so attributes may carry style; style elements
// and script still may not.
const CSP: &str = "default-src 'none'; style-src 'self' https://fonts.googleapis.com; \
style-src-attr 'unsafe-inline'; \
font-src https://fonts.gstatic.com; img-src 'self' https://mzizi.dev; base-uri 'none'; form-action 'self'; \
frame-ancestors 'none'";

fn respond(status: StatusCode, asset: &Asset, head: bool) -> Response {
    let body = if head {
        Body::empty()
    } else {
        Body::from(asset.body.clone())
    };
    let mut response = Response::new(body);
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(asset.content_type),
    );
    headers.insert(
        "x-robots-tag",
        HeaderValue::from_static("noindex, nofollow"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(), microphone=(), geolocation=(), payment=()"),
    );
    let page = asset.content_type.starts_with("text/html");
    if page {
        headers.insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(CSP),
        );
    }
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(if page {
            "no-cache"
        } else {
            "public, max-age=300"
        }),
    );
    response
}

fn plain(status: StatusCode, text: &'static str) -> Response {
    let mut response = Response::new(Body::from(text));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    response
}

async fn handle(State(served): State<Arc<Served>>, method: Method, uri: Uri) -> Response {
    let head = method == Method::HEAD;
    if method != Method::GET && !head {
        let mut response = plain(StatusCode::METHOD_NOT_ALLOWED, "GET and HEAD only\n");
        response
            .headers_mut()
            .insert(header::ALLOW, HeaderValue::from_static("GET, HEAD"));
        return response;
    }
    let path = uri.path();
    if path == "/healthz" {
        return plain(StatusCode::OK, "ok\n");
    }
    if path == "/search" {
        let query = uri
            .query()
            .and_then(|q| q.split('&').find_map(|pair| pair.strip_prefix("q=")))
            .map(decode)
            .unwrap_or_default();
        let asset = Asset {
            content_type: "text/html; charset=utf-8",
            body: served.site.search(&query).into_bytes(),
        };
        return respond(StatusCode::OK, &asset, head);
    }
    // The overview's contract bench: drawn with its step buttons, for the heights the query asks.
    if path == "/" {
        if let Some(asset) = served.site.files.get(path) {
            let page = String::from_utf8_lossy(&asset.body);
            if page.contains("<!--bench-src-->") {
                let query = uri.query().unwrap_or("");
                let heights = crate::overview_page::bench_heights(query);
                let tab = decode(&crate::overview_page::requested_tab(query));
                let asset = Asset {
                    content_type: asset.content_type,
                    body: crate::overview_page::with_bench(&page, &heights, &tab).into_bytes(),
                };
                return respond(StatusCode::OK, &asset, head);
            }
        }
    }
    if path == "/components" {
        if let (Some(query), Some(asset)) = (uri.query(), served.site.files.get(path)) {
            let (mut q, mut kind) = (String::new(), String::new());
            for pair in query.split('&') {
                match pair.split_once('=') {
                    Some(("q", v)) => q = decode(v),
                    // The last one wins: the pressed button comes after the hidden field.
                    Some(("type", v)) => kind = decode(v),
                    _ => {}
                }
            }
            let page = String::from_utf8_lossy(&asset.body);
            let asset = Asset {
                content_type: asset.content_type,
                body: crate::components_page::filter(&page, &q, &kind).into_bytes(),
            };
            return respond(StatusCode::OK, &asset, head);
        }
    }
    if let Some(asset) = served.site.files.get(path) {
        return respond(StatusCode::OK, asset, head);
    }
    if let Some(log) = served.logs.get(path) {
        let asset = Asset {
            content_type: "text/plain; charset=utf-8",
            body: log.clone(),
        };
        return respond(StatusCode::OK, &asset, head);
    }
    // `/components/` to `/components`, as mzizi.dev does.
    let without = path.trim_end_matches('/');
    if without != path && !without.is_empty() && served.site.files.contains_key(without) {
        let mut response = plain(StatusCode::PERMANENT_REDIRECT, "");
        if let Ok(location) = HeaderValue::from_str(without) {
            response.headers_mut().insert(header::LOCATION, location);
        }
        return response;
    }
    respond(StatusCode::NOT_FOUND, &served.site.not_found, head)
}

/// A query string value: `+` as a space and `%XX` escapes, with anything malformed kept as is.
fn decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() && raw.is_char_boundary(i + 3) => {
                match u8::from_str_radix(&raw[i + 1..i + 3], 16) {
                    Ok(b) => {
                        out.push(b);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).chars().take(100).collect()
}

/// Serves until SIGTERM or Ctrl-C.
///
/// # Errors
///
/// When the address cannot be bound or the server fails.
pub async fn serve(addr: SocketAddr, served: Served) -> std::io::Result<()> {
    let app = Router::new().fallback(handle).with_state(Arc::new(served));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("mzizi-beta: serving on http://{addr}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await
}

async fn shutdown() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = term => {},
    }
}
