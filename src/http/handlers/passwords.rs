use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::Inertia;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordChange {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn update(
    auth: Auth<User>,
    inertia: Inertia,
    Valid(form): Valid<PasswordChange>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    {
        inertia.flash("toast", "Password changed. Other devices were logged out.");
        Ok(Redirect::back())
    }
}
