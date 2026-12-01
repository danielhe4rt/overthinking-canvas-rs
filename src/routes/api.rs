use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::mcp;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .post("/mcp", mcp::store)
        .middleware(mcp::BODY_LIMIT)
        .middleware(mcp::guard);
    route.get("/mcp", mcp::unsupported);
    route.delete("/mcp", mcp::unsupported);
}
