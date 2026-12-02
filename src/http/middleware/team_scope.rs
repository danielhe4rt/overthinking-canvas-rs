use laravel::auth::Authenticated;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::{Team, TeamPolicy, User};

/// Lets through only members of the `{team}` in the URL. Everyone else gets a `404`, so a team
/// slug never reveals that the team exists.
#[middleware]
pub async fn ensure_team_member(
    team: Team,
    Authenticated(user): Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    user.authorize(TeamPolicy::view, &team).await?;

    Ok(next.run(request).await)
}
