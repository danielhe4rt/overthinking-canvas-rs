use laravel::auth::Authenticated;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileForm {
    #[validate(required, max_length(120))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn edit() -> Page {
    inertia::render("Settings/Account/Profile", props! {})
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<ProfileForm>,
) -> laravel::Result<Redirect> {
    let email_taken = form.email != user.email && User::first_where(User::email.eq(&form.email)).await?.is_some();
    if email_taken {
        let mut errors = InvalidInput::new();
        errors.add("email", "Another account uses this email.");
        return Err(errors.into());
    }

    update!(user {
        name: form.name.trim(),
        email: &form.email
    })
    .await?;

    {
        inertia.flash("toast", "Profile saved.");
        Ok(Redirect::back())
    }
}
