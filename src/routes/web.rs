use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    api_tokens, canvas_export_uploads, canvas_exports, canvas_images, canvas_thumbnails, canvas_views, canvases, home,
    invitations, passwords, profile, projects, question_replies, question_resolutions, questions, registrations,
    sessions, spec_decisions, spec_freezes, specs, team_invitations, team_members, team_storage, teams,
};
use crate::http::middleware::ensure_team_member;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
    });

    route.get("/invites/{token}", invitations::show);

    route.scope_bindings().group(|route| {
        route.get("/t/{team}/c/{canvas}/view", canvas_views::show);
        route.get("/t/{team}/c/{canvas}/export", canvas_exports::show);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", home::show);
        route.post("/logout", sessions::destroy);
        route.post("/invites/{token}", invitations::update);

        route.get("/settings/profile", profile::edit);
        route.put("/settings/profile", profile::update);
        route.put("/settings/password", passwords::update);
        route.get("/settings/teams", teams::index);
        route.post("/teams", teams::store);

        route
            .prefix("/t/{team}")
            .middleware(ensure_team_member)
            .scope_bindings()
            .group(team_routes);
    });

    route.fallback(async || laravel::abort(404));
}

fn team_routes(route: &mut Router) {
    route.get("/", canvases::index);
    route.get("/c/{canvas}", canvases::show);
    route.post("/c/{canvas}/export-uploads", canvas_export_uploads::store);
    route.get("/c/{canvas}/thumb.png", canvas_thumbnails::show);
    route.post("/c/{canvas}/questions", questions::store);
    route
        .post("/c/{canvas}/images", canvas_images::store)
        .middleware(canvas_images::UPLOAD_LIMIT);

    route.post("/c/{canvas}/questions/{question}/replies", question_replies::store);
    route.post(
        "/c/{canvas}/questions/{question}/resolution",
        question_resolutions::store,
    );
    route.delete(
        "/c/{canvas}/questions/{question}/resolution",
        question_resolutions::destroy,
    );
    route.get("/questions", questions::index);

    route.get("/specs", specs::index);
    route.get("/specs/{spec_product}", specs::show);
    route.post("/specs/{spec_product}/decisions", spec_decisions::store);
    route.post("/specs/{spec_product}/freezes", spec_freezes::store);

    route.get("/settings", teams::edit);
    route.put("/settings", teams::update);
    route.delete("/settings", teams::destroy);

    route.get("/settings/members", team_members::index);
    route.put("/settings/members/{team_member}", team_members::update);
    route.delete("/settings/members/{team_member}", team_members::destroy);
    route.post("/settings/invitations", team_invitations::store);
    route.delete("/settings/invitations/{team_invitation}", team_invitations::destroy);

    route.get("/settings/projects", projects::index);
    route.put("/settings/projects/{project}", projects::update);
    route.delete("/settings/projects/{project}", projects::destroy);

    route.get("/settings/storage", team_storage::edit);
    route.put("/settings/storage", team_storage::update);
    route.delete("/settings/storage", team_storage::destroy);

    route.get("/settings/agent", api_tokens::index);
    route.post("/settings/agent", api_tokens::store);
    route.delete("/settings/agent/{api_token}", api_tokens::destroy);
}
