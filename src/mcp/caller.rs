use crate::actions::teams;
use crate::config::mcp::Mcp;
use crate::models::{Team, User};

/// Who an MCP request speaks for: the team every tool works in, and the person behind the token.
/// A local agent without a token has no person.
pub struct Caller {
    pub team: Team,
    pub user: Option<User>,
    pub local_files: bool,
}

impl Caller {
    /// The caller behind `bearer`, or the local team when the server runs in local mode and the
    /// request has no token. `None` means the request is refused with a `401`.
    pub async fn resolve(bearer: Option<&str>) -> laravel::Result<Option<Self>> {
        let config = laravel::config().section::<Mcp>().clone();

        if let Some(token) = bearer {
            let resolved = teams::resolve_token(token).await?;
            return Ok(resolved.map(|(user, team)| Self {
                team,
                user: Some(user),
                local_files: config.local_files,
            }));
        }

        if !config.local_files {
            return Ok(None);
        }

        let team = match config
            .local_team
            .as_deref()
            .map(str::trim)
            .filter(|slug| !slug.is_empty())
        {
            Some(slug) => Team::first_where(Team::slug.eq(slug)).await?,
            None => Team::query().order_by(Team::id).first().await?,
        };

        Ok(team.map(|team| Self {
            team,
            user: None,
            local_files: true,
        }))
    }
}
