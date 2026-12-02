use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::teams;
use crate::http::handlers::canvases;
use crate::models::User;

/// Sends a logged-in user to the canvases of their home team, creating a personal team for an
/// account that somehow has none.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let team = match teams::home_team(&user).await? {
        Some(team) => team,
        None => teams::create_team(&user, &user.name, true).await?,
    };

    Ok(redirect!(canvases::index, &team))
}
