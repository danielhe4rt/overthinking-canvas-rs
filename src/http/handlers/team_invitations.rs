use laravel::auth::Authenticated;
use laravel::inertia::Inertia;
use laravel::mail;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::actions::teams;
use crate::http::handlers::invitations;
use crate::mail::{TeamInvitationMail, sends_email};
use crate::models::{Role, Team, TeamInvitation, TeamMember, TeamPolicy, User};

/// The roles an invitation may give: ownership is handed over to members, never invited.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InvitedRole {
    Member,
    Admin,
}

impl From<InvitedRole> for Role {
    fn from(role: InvitedRole) -> Self {
        match role {
            InvitedRole::Member => Role::Member,
            InvitedRole::Admin => Role::Admin,
        }
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewInvitation {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    role: InvitedRole,
}

pub async fn store(
    team: Team,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<NewInvitation>,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::manage, &team).await?;

    if is_member(&team, &form.email).await? {
        return {
            inertia.flash("error", format!("{} is already in this team.", form.email));
            Ok(Redirect::back())
        };
    }

    let issued = teams::invite(&team, &user, &form.email, form.role.into()).await?;
    let link = route!(invitations::show, &issued.token)?;
    let message = TeamInvitationMail {
        team: team.name.clone(),
        inviter: user.name.clone(),
        role: role_name(issued.invitation.role).to_owned(),
        url: link.clone(),
    };
    let emailed = match mail::to(issued.invitation.email.as_str()).send(message).await {
        Ok(_) => sends_email(),
        Err(error) => {
            tracing::warn!(%error, team = team.slug, "invitation email not sent");
            false
        }
    };

    {
        inertia.flash(
            "invite",
            serde_json::json!({ "email": issued.invitation.email, "link": link, "emailed": emailed }),
        );
        Ok(Redirect::back())
    }
}

pub async fn destroy(
    team: Team,
    team_invitation: TeamInvitation,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::manage, &team).await?;

    team_invitation.delete().await?;

    {
        inertia.flash("toast", "Invite canceled.");
        Ok(Redirect::back())
    }
}

async fn is_member(team: &Team, email: &str) -> laravel::Result<bool> {
    let Some(user) = User::first_where(User::email.eq(email)).await? else {
        return Ok(false);
    };

    Ok(team
        .members()
        .filter(TeamMember::user_id.eq(user.id))
        .first()
        .await?
        .is_some())
}

fn role_name(role: Role) -> &'static str {
    match role {
        Role::Owner => "an owner",
        Role::Admin => "an admin",
        Role::Member => "a member",
    }
}
