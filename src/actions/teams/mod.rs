//! Creating teams and changing who belongs to them. Every path that adds or removes a member goes
//! through here, so the "a team always has an owner" rule lives in one place.

mod adopt;
mod initial_account;
mod invitations;
mod members;
mod tokens;

use laravel::db;
use laravel::model::create;

use crate::models::{Role, Team, TeamMember, User};

pub use adopt::{Adopted, adopt};
pub use initial_account::{EnsuredAccount, ensure_account};
pub use invitations::{AcceptError, IssuedInvitation, accept, invite};
pub use members::{MemberError, change_role, remove};
pub use tokens::{IssuedToken, issue_token, resolve_token};

/// Creates a team owned by `user`, with `user` as its first member.
pub async fn create_team(user: &User, name: &str, personal: bool) -> laravel::Result<Team> {
    let slug = available_slug(name).await?;

    db::transaction(async |_| {
        let team = create!(Team {
            name: name.trim(),
            slug: &slug,
            personal,
            owner_id: user.id,
        })
        .await?;
        create!(TeamMember {
            team_id: team.id,
            user_id: user.id,
            role: Role::Owner,
        })
        .await?;

        Ok(team)
    })
    .await
}

/// The team a user lands on: their personal team, or the first team they joined.
pub async fn home_team(user: &User) -> laravel::Result<Option<Team>> {
    let personal = Team::query()
        .filter(Team::owner_id.eq(user.id))
        .filter(Team::personal.eq(true))
        .first()
        .await?;
    if personal.is_some() {
        return Ok(personal);
    }

    let first = user.memberships().order_by(TeamMember::id).first().await?;
    match first {
        Some(member) => Team::find(member.team_id).await,
        None => Ok(None),
    }
}

/// Every team `user` belongs to, with their role, ordered by name.
pub async fn teams_of(user: &User) -> laravel::Result<Vec<(Team, Role)>> {
    let memberships = user.memberships().get().await?;
    let ids: Vec<i64> = memberships.iter().map(|member| member.team_id).collect();
    let mut teams = Team::query().filter(Team::id.is_in(ids)).get().await?;
    teams.sort_by_key(|team| team.name.to_lowercase());

    Ok(teams
        .into_iter()
        .filter_map(|team| {
            let role = memberships.iter().find(|member| member.team_id == team.id)?.role;
            Some((team, role))
        })
        .collect())
}

/// A URL-safe slug for `name` that no team uses yet: `acme`, then `acme-2`, `acme-3`...
pub async fn available_slug(name: &str) -> laravel::Result<String> {
    let base = slugify(name);
    let base = if base.is_empty() { "team".to_owned() } else { base };
    let mut candidate = base.clone();
    let mut suffix = 2;

    while is_taken(&candidate).await? {
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }

    Ok(candidate)
}

async fn is_taken(slug: &str) -> laravel::Result<bool> {
    let reserved = RESERVED_SLUGS.contains(&slug);

    Ok(reserved || Team::first_where(Team::slug.eq(slug)).await?.is_some())
}

const RESERVED_SLUGS: &[&str] = &["new", "settings", "admin", "api"];

pub fn slugify(text: &str) -> String {
    let mut slug = String::new();

    for character in text.trim().to_lowercase().chars() {
        let ascii = fold_accent(character);
        if ascii.is_ascii_alphanumeric() {
            slug.push(ascii);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }

    slug.trim_end_matches('-')
        .chars()
        .take(48)
        .collect::<String>()
        .trim_end_matches('-')
        .to_owned()
}

fn fold_accent(character: char) -> char {
    match character {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        other => other,
    }
}
