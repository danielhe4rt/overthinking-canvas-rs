//! The two ways into a canvas page outside the team routes: a member's session, or a signed URL
//! that the server hands to its own headless Chromium and to the agent.

use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::{Team, User};

pub enum Access {
    Granted,
    Login,
    Hidden,
}

pub async fn canvas_access(team: &Team, auth: &Auth<User>, request: &Request) -> laravel::Result<Access> {
    if request.has_valid_signature() {
        return Ok(Access::Granted);
    }

    let Some(user) = auth.user().await? else {
        return Ok(Access::Login);
    };
    let is_member = team.role_of(&user).await?.is_some();

    Ok(if is_member { Access::Granted } else { Access::Hidden })
}

/// The response for a request that may not see the page, or `None` when it may.
pub async fn refuse(team: &Team, auth: &Auth<User>, request: &Request) -> laravel::Result<Option<Response>> {
    Ok(match canvas_access(team, auth, request).await? {
        Access::Granted => None,
        Access::Login => Some(Redirect::to("/login").into_response()),
        Access::Hidden => Some(laravel::abort(404).into_response()),
    })
}
