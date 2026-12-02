use laravel::auth::{Auth, Authenticated};
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::teams::{self, AcceptError};
use crate::http::handlers::canvases;
use crate::models::{Role, Team, TeamInvitation, User};

#[derive(Serialize)]
struct InvitationView {
    team: String,
    email: String,
    role: Role,
    inviter: Option<String>,
    is_open: bool,
}

/// The landing page of an invite link. A guest is sent back here after logging in or creating
/// an account.
pub async fn show(Params(token): Params<String>, auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    let invitation = TeamInvitation::for_token(&token).await?;
    let user = auth.user().await?;

    if user.is_none() {
        request.session()?.put("url.intended", request.full_url());
    }

    let view = match invitation {
        Some(invitation) => Some(describe(invitation).await?),
        None => None,
    };

    Ok(inertia::render(
        "Invitations/Show",
        props! { invitation => view, token, signed_in_as => user.map(|user| user.email) },
    ))
}

pub async fn update(
    Params(token): Params<String>,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    let invitation = TeamInvitation::for_token(&token).await?.or_abort(404)?;

    match teams::accept(invitation, &user).await {
        Ok(team) => Ok(redirect!(canvases::index, &team)),
        Err(AcceptError::Failed(error)) => Err(error),
        Err(refused) => {
            inertia.flash("error", refused.to_string());
            Ok(Redirect::back())
        }
    }
}

async fn describe(invitation: TeamInvitation) -> laravel::Result<InvitationView> {
    let team = Team::find(invitation.team_id).await?;
    let inviter = match invitation.invited_by {
        Some(id) => User::find(id).await?.map(|user| user.name),
        None => None,
    };

    Ok(InvitationView {
        team: team.map(|team| team.name).unwrap_or_default(),
        is_open: invitation.is_pending(),
        email: invitation.email,
        role: invitation.role,
        inviter,
    })
}
