use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            middleware.trust_hosts(trusted_hosts(&config.app.url));
            middleware.trust_proxies(["127.0.0.1", "::1"]);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

/// The local addresses, plus the host of `APP_URL` when the server runs behind a domain.
fn trusted_hosts(app_url: &str) -> Vec<String> {
    let mut hosts = vec!["127.0.0.1".to_owned(), "localhost".to_owned()];
    let authority = app_url.split_once("://").map_or(app_url, |(_, rest)| rest);
    let host = authority.split(['/', ':']).next().unwrap_or_default();

    if !host.is_empty() && !hosts.iter().any(|known| known == host) {
        hosts.push(host.to_owned());
    }

    hosts
}

pub fn create() -> Application {
    configure().create()
}
