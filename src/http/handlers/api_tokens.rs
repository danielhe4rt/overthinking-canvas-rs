use laravel::auth::Authenticated;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::teams;
use crate::models::{ApiToken, Team, User};

#[derive(Serialize)]
struct TokenRow {
    id: i64,
    name: String,
    last_four: String,
    last_used_at: Option<Timestamp>,
    created_at: Timestamp,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewToken {
    #[validate(required, max_length(60))]
    name: String,
}

/// The user's own MCP tokens for this team, and the address the agent connects to.
pub async fn index(team: Team, Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tokens = ApiToken::query()
        .filter(ApiToken::team_id.eq(team.id))
        .filter(ApiToken::user_id.eq(user.id))
        .order_by(ApiToken::id.desc())
        .get()
        .await?;
    let rows: Vec<TokenRow> = tokens
        .into_iter()
        .map(|token| TokenRow {
            id: token.id,
            name: token.name,
            last_four: token.last_four,
            last_used_at: token.last_used_at,
            created_at: token.created_at,
        })
        .collect();

    Ok(inertia::render(
        "Settings/Team/Agent",
        props! { tokens => rows, mcp_url => format!("{}/api/mcp", laravel::config().app.url) },
    ))
}

pub async fn store(
    team: Team,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<NewToken>,
) -> laravel::Result<Redirect> {
    let issued = teams::issue_token(&user, &team, &form.name).await?;

    {
        inertia.flash(
            "token",
            serde_json::json!({ "name": issued.token.name, "plain": issued.plain }),
        );
        Ok(Redirect::back())
    }
}

pub async fn destroy(
    team: Team,
    api_token: ApiToken,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    let is_own = api_token.user_id == user.id && api_token.team_id == team.id;
    laravel::abort_unless(is_own, 404)?;

    api_token.delete().await?;

    {
        inertia.flash("toast", "Token revoked. Agents using it stop working now.");
        Ok(Redirect::back())
    }
}
