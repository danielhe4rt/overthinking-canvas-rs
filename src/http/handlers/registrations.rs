use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::actions::teams;
use crate::http::handlers::home;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(120))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", props! {})
}

/// Creates the account and its personal team, then logs the person in, back to an invite link
/// when they came from one.
pub async fn store(auth: Auth<User>, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    let name = form.name.trim();
    let user = create!(User {
        name,
        email: &form.email,
        password: &form.password,
    })
    .await?;
    teams::create_team(&user, name, true).await?;

    auth.login(&user).await?;

    Ok(Redirect::intended(home::show, ()))
}
