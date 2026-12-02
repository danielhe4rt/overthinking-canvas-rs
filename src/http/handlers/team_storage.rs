use laravel::auth::Authenticated;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::models::{Team, TeamPolicy, User};
use crate::support::waifuvault;

#[laravel::input]
#[validate(authenticated)]
pub struct BucketToken {
    #[validate(required, max_length(200))]
    bucket: String,
}

pub async fn edit(team: Team) -> Page {
    inertia::render(
        "Settings/Team/Storage",
        props! { connected => team.bucket().is_some(), hint => team.bucket_hint() },
    )
}

/// Saves the team's bucket once WaifuVault confirms it knows the token.
pub async fn update(
    mut team: Team,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<BucketToken>,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::manage, &team).await?;
    let bucket = form.bucket.trim().to_owned();

    let files = match waifuvault::bucket_file_count(&bucket).await {
        Ok(files) => files,
        Err(refused) => {
            let mut errors = InvalidInput::new();
            errors.add("bucket", refused.0);
            return Err(errors.into());
        }
    };

    update!(team {
        waifuvault_bucket: Some(bucket)
    })
    .await?;

    let message = match files {
        1 => "Bucket connected. It holds 1 file.".to_owned(),
        files => format!("Bucket connected. It holds {files} files."),
    };

    {
        inertia.flash("toast", message);
        Ok(Redirect::back())
    }
}

pub async fn destroy(
    mut team: Team,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::manage, &team).await?;

    update!(team {
        waifuvault_bucket: None::<String>
    })
    .await?;

    {
        inertia.flash("toast", "Bucket disconnected. New uploads go without a bucket.");
        Ok(Redirect::back())
    }
}
