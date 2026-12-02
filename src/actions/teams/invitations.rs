use std::time::Duration;

use laravel::db;
use laravel::model::{create, update};
use thiserror::Error;

use crate::models::team_invitation::token_hash;
use crate::models::{Role, Team, TeamInvitation, TeamMember, User};

const VALID_FOR: Duration = Duration::from_secs(7 * 24 * 3600);

pub struct IssuedInvitation {
    pub invitation: TeamInvitation,
    pub token: String,
}

/// Opens a seat in `team` for `email`. A pending invitation for the same email is replaced, so
/// only the newest link works.
pub async fn invite(team: &Team, inviter: &User, email: &str, role: Role) -> laravel::Result<IssuedInvitation> {
    let email = email.trim().to_lowercase();
    let token = format!("inv_{}", laravel::str::random(40));

    TeamInvitation::query()
        .filter(TeamInvitation::team_id.eq(team.id))
        .filter(TeamInvitation::email.eq(&email))
        .filter(TeamInvitation::accepted_at.is_null())
        .delete()
        .await?;

    let invitation = create!(TeamInvitation {
        team_id: team.id,
        email: &email,
        role,
        token_hash: token_hash(&token),
        invited_by: inviter.id,
        expires_at: laravel::now() + VALID_FOR,
    })
    .await?;

    Ok(IssuedInvitation { invitation, token })
}

#[derive(Debug, Error)]
pub enum AcceptError {
    #[error("This invite has expired or was already used. Ask for a new one.")]
    Closed,
    #[error("This invite is for {0}. Log in with that email to accept it.")]
    OtherEmail(String),
    #[error("{0}")]
    Failed(laravel::Error),
}

/// Puts `user` in the invitation's team. Accepting twice, or as a member already, is harmless.
pub async fn accept(invitation: TeamInvitation, user: &User) -> Result<Team, AcceptError> {
    if !invitation.is_pending() {
        return Err(AcceptError::Closed);
    }
    let is_invited_email = invitation.email.eq_ignore_ascii_case(user.email.trim());
    if !is_invited_email {
        return Err(AcceptError::OtherEmail(invitation.email.clone()));
    }

    let team = Team::find(invitation.team_id).await?.ok_or(AcceptError::Closed)?;
    let role = invitation.role;

    db::transaction(async |_| {
        if team.role_of(user).await?.is_none() {
            create!(TeamMember {
                team_id: team.id,
                user_id: user.id,
                role,
            })
            .await?;
        }
        let mut invitation = invitation;
        update!(invitation {
            accepted_at: laravel::now()
        })
        .await?;

        Ok::<_, laravel::Error>(())
    })
    .await?;

    Ok(team)
}

impl From<laravel::Error> for AcceptError {
    fn from(error: laravel::Error) -> Self {
        Self::Failed(error)
    }
}
