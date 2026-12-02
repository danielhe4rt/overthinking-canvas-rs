use laravel::model::create;

use super::{Adopted, adopt, create_team, home_team};
use crate::models::{Team, User};

/// The account and the data `ensure_account` found or put in place.
pub struct EnsuredAccount {
    pub user: User,
    pub team: Team,
    pub created: bool,
    pub adopted: Adopted,
}

/// Makes sure the account with `email` exists with a team of its own, and moves every canvas and
/// image without a team into that team. An existing account keeps its password.
pub async fn ensure_account(name: &str, email: &str, password: &str) -> laravel::Result<EnsuredAccount> {
    let email = email.trim().to_lowercase();
    let existing = User::first_where(User::email.eq(&email)).await?;
    let created = existing.is_none();

    let user = match existing {
        Some(user) => user,
        None => {
            create!(User {
                name: name.trim(),
                email: &email,
                password,
            })
            .await?
        }
    };
    let team = match home_team(&user).await? {
        Some(team) => team,
        None => create_team(&user, &user.name, true).await?,
    };
    let adopted = adopt(&team).await?;

    Ok(EnsuredAccount {
        user,
        team,
        created,
        adopted,
    })
}
