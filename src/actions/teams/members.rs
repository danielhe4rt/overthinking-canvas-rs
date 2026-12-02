use laravel::model::update;
use thiserror::Error;

use crate::models::{ApiToken, Role, Team, TeamMember};

#[derive(Debug, Error)]
pub enum MemberError {
    #[error("A team needs an owner. Make someone else an owner first.")]
    LastOwner,
    #[error("Only owners can change an owner or make someone an owner.")]
    OwnersOnly,
    #[error("{0}")]
    Failed(laravel::Error),
}

/// Gives `member` a new role, when the acting role allows it and the team keeps an owner.
pub async fn change_role(team: &Team, actor: Role, member: &mut TeamMember, role: Role) -> Result<(), MemberError> {
    let touches_owner = member.role == Role::Owner || role == Role::Owner;
    if touches_owner && actor != Role::Owner {
        return Err(MemberError::OwnersOnly);
    }

    let demotes_last_owner = member.role == Role::Owner && role != Role::Owner && owner_count(team).await? == 1;
    if demotes_last_owner {
        return Err(MemberError::LastOwner);
    }

    update!(member { role }).await?;

    Ok(())
}

/// Takes `member` out of the team, with their MCP tokens for it. `actor` is the role of whoever
/// asks: a member may only remove themselves.
pub async fn remove(team: &Team, actor: Role, member: TeamMember) -> Result<(), MemberError> {
    if member.role == Role::Owner && actor != Role::Owner {
        return Err(MemberError::OwnersOnly);
    }

    let is_last_owner = member.role == Role::Owner && owner_count(team).await? == 1;
    if is_last_owner {
        return Err(MemberError::LastOwner);
    }

    ApiToken::query()
        .filter(ApiToken::team_id.eq(team.id))
        .filter(ApiToken::user_id.eq(member.user_id))
        .delete()
        .await?;
    member.delete().await?;

    Ok(())
}

async fn owner_count(team: &Team) -> laravel::Result<u64> {
    team.members().filter(TeamMember::role.eq(Role::Owner)).count().await
}

impl From<laravel::Error> for MemberError {
    fn from(error: laravel::Error) -> Self {
        Self::Failed(error)
    }
}
