use laravel::model::{create, update};

use crate::models::team_invitation::token_hash;
use crate::models::{ApiToken, Team, User};

/// A token as it exists for one moment: the plain text goes to the user once, the model keeps
/// only its hash.
pub struct IssuedToken {
    pub token: ApiToken,
    pub plain: String,
}

pub async fn issue_token(user: &User, team: &Team, name: &str) -> laravel::Result<IssuedToken> {
    let plain = format!("oc_{}", laravel::str::random(40));
    let last_four: String = plain.chars().skip(plain.len() - 4).collect();

    let token = create!(ApiToken {
        user_id: user.id,
        team_id: team.id,
        name: name.trim(),
        token_hash: token_hash(&plain),
        last_four,
    })
    .await?;

    Ok(IssuedToken { token, plain })
}

/// The user and team a bearer token speaks for, while the user is still a member of the team.
pub async fn resolve_token(plain: &str) -> laravel::Result<Option<(User, Team)>> {
    let Some(mut token) = ApiToken::for_plain(plain).await? else {
        return Ok(None);
    };
    let (Some(user), Some(team)) = (User::find(token.user_id).await?, Team::find(token.team_id).await?) else {
        return Ok(None);
    };
    if team.role_of(&user).await?.is_none() {
        return Ok(None);
    }

    update!(token {
        last_used_at: laravel::now()
    })
    .await?;

    Ok(Some((user, team)))
}
