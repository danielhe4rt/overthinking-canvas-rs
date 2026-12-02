use laravel::http::middleware::LimitBody;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::mcp::{self, Caller, Exchange};

/// The largest message the agent may send, such as a canvas document with inline SVGs.
pub const BODY_LIMIT: LimitBody = LimitBody::megabytes(16);

/// Answers one message for the team behind the bearer token. Without a valid token, a `401` that
/// tells the client to authenticate, unless the server runs in local mode.
pub async fn store(request: Request) -> laravel::Result<Response> {
    let Some(caller) = Caller::resolve(request.bearer_token()).await? else {
        return Ok(unauthorized());
    };
    let body = request.content().map(|bytes| bytes.as_ref()).unwrap_or_default();

    Ok(match mcp::exchange(body, &caller).await {
        Exchange::Accepted => StatusCode::ACCEPTED.into_response(),
        Exchange::Reply(response) => Json(response).into_response(),
        Exchange::Malformed(response) => (StatusCode::BAD_REQUEST, Json(response)).into_response(),
    })
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        [("www-authenticate", "Bearer realm=\"overthinking-canvas\"")],
        "Send a team token as Authorization: Bearer <token>. Create one in the team settings, under Agent.",
    )
        .into_response()
}

/// The transport only takes POST: no SSE stream to open and no session to close.
pub async fn unsupported() -> Response {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        [("allow", "POST")],
        "Use POST with a JSON-RPC message.",
    )
        .into_response()
}

/// Refuses browser pages from other origins, then reads the body here so a body that isn't JSON
/// gets a JSON-RPC parse error instead of the framework's own `400`.
#[middleware]
pub async fn guard(mut request: Request, next: Next) -> laravel::Result<Response> {
    let origin = request.header("origin");
    if origin.is_some_and(|origin| !is_trusted_origin(origin)) {
        return Ok((StatusCode::FORBIDDEN, "Origin not allowed.").into_response());
    }

    if let Err(error) = request.load_input().await {
        let is_unreadable = error.status() == StatusCode::BAD_REQUEST;
        if !is_unreadable {
            return Err(error);
        }
        return Ok((StatusCode::BAD_REQUEST, Json(mcp::parse_error())).into_response());
    }

    Ok(next.run(request).await)
}

/// Whether a browser page at `origin` may call the MCP: only this server's own address, on
/// 127.0.0.1 or localhost, so a page on another site can't reach it through DNS rebinding.
fn is_trusted_origin(origin: &str) -> bool {
    let app_url = &laravel::config().app.url;
    let (scheme, rest) = app_url.split_once("://").unwrap_or(("http", app_url));
    let authority = rest.split('/').next().unwrap_or_default();
    let port = authority
        .rsplit_once(':')
        .map(|(_, port)| format!(":{port}"))
        .unwrap_or_default();

    let trusted = [
        format!("{scheme}://{authority}"),
        format!("{scheme}://127.0.0.1{port}"),
        format!("{scheme}://localhost{port}"),
    ];

    trusted.iter().any(|trusted| trusted == origin)
}
