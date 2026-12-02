use laravel::auth::Authenticated;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::teams::{self, MemberError};
use crate::http::handlers::home;
use crate::models::{Role, Team, TeamInvitation, TeamMember, TeamPolicy, User};

#[derive(Serialize)]
struct MemberRow {
    id: i64,
    name: String,
    email: String,
    role: Role,
    is_me: bool,
    joined_at: Timestamp,
}

#[derive(Serialize)]
struct InvitationRow {
    id: i64,
    email: String,
    role: Role,
    expires_at: Timestamp,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RoleChange {
    #[validate(required)]
    role: Role,
}

pub async fn index(team: Team, Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let members = team
        .members()
        .with(TeamMember::user)
        .order_by(TeamMember::id)
        .get()
        .await?;
    let invitations = TeamInvitation::query()
        .filter(TeamInvitation::team_id.eq(team.id))
        .filter(TeamInvitation::accepted_at.is_null())
        .filter(TeamInvitation::expires_at.gt(laravel::now()))
        .order_by(TeamInvitation::id.desc())
        .get()
        .await?;

    let mut rows: Vec<MemberRow> = members
        .iter()
        .map(|member| MemberRow {
            id: member.id,
            name: member.user.name.clone(),
            email: member.user.email.clone(),
            role: member.role,
            is_me: member.user_id == user.id,
            joined_at: member.created_at,
        })
        .collect();
    rows.sort_by(|a, b| {
        b.role
            .cmp(&a.role)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    let invitations: Vec<InvitationRow> = invitations
        .iter()
        .map(|invitation| InvitationRow {
            id: invitation.id,
            email: invitation.email.clone(),
            role: invitation.role,
            expires_at: invitation.expires_at,
        })
        .collect();

    Ok(inertia::render(
        "Settings/Team/Members",
        props! { members => rows, invitations, sends_email => crate::mail::sends_email() },
    ))
}

pub async fn update(
    team: Team,
    mut team_member: TeamMember,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<RoleChange>,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::manage, &team).await?;
    let actor = team.role_of(&user).await?.or_abort(404)?;

    match teams::change_role(&team, actor, &mut team_member, form.role).await {
        Ok(()) => {
            inertia.flash("toast", "Role updated.");
            Ok(Redirect::back())
        }
        Err(MemberError::Failed(error)) => Err(error),
        Err(refused) => {
            inertia.flash("error", refused.to_string());
            Ok(Redirect::back())
        }
    }
}

/// Removes a member, or lets a member leave when they remove themselves.
pub async fn destroy(
    team: Team,
    team_member: TeamMember,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    let is_leaving = team_member.user_id == user.id;
    if !is_leaving {
        user.authorize(TeamPolicy::manage, &team).await?;
    }
    let actor = team.role_of(&user).await?.or_abort(404)?;

    match teams::remove(&team, actor, team_member).await {
        Ok(()) if is_leaving => Ok(redirect!(home::show)),
        Ok(()) => {
            inertia.flash("toast", "Member removed.");
            Ok(Redirect::back())
        }
        Err(MemberError::Failed(error)) => Err(error),
        Err(refused) => {
            inertia.flash("error", refused.to_string());
            Ok(Redirect::back())
        }
    }
}
