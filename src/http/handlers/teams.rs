use laravel::auth::Authenticated;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::teams;
use crate::http::handlers::{canvases, home};
use crate::models::{Team, TeamPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct TeamName {
    #[validate(required, max_length(80))]
    name: String,
}

#[derive(Serialize)]
struct TeamDetails {
    slug: String,
    name: String,
    personal: bool,
    members: u64,
    canvases: u64,
    projects: u64,
}

/// The account's list of teams. The teams themselves arrive as the shared `teams` prop.
pub async fn index() -> Page {
    inertia::render("Settings/Account/Teams", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<TeamName>,
) -> laravel::Result<Redirect> {
    let team = teams::create_team(&user, &form.name, false).await?;

    Ok(redirect!(canvases::index, &team))
}

pub async fn edit(team: Team) -> laravel::Result<Page> {
    let details = TeamDetails {
        members: team.members().count().await?,
        canvases: team.canvases().count().await?,
        projects: team.projects().count().await?,
        slug: team.slug.clone(),
        name: team.name.clone(),
        personal: team.personal,
    };

    Ok(inertia::render("Settings/Team/General", props! { details }))
}

pub async fn update(
    mut team: Team,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<TeamName>,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::manage, &team).await?;

    update!(team { name: form.name.trim() }).await?;

    {
        inertia.flash("toast", "Team renamed.");
        Ok(Redirect::back())
    }
}

pub async fn destroy(team: Team, Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::delete, &team).await?;

    team.delete().await?;

    Ok(redirect!(home::show))
}
