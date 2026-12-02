use laravel::auth::Authenticated;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Canvas, Project, Team, TeamPolicy, User};

#[derive(Serialize)]
struct ProjectRow {
    id: i64,
    name: String,
    slug: String,
    canvases: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProjectName {
    #[validate(required, max_length(80))]
    name: String,
}

pub async fn index(team: Team) -> laravel::Result<Page> {
    let projects = team.projects().order_by(Project::name).get().await?;
    let mut rows = Vec::with_capacity(projects.len());
    for project in &projects {
        rows.push(ProjectRow {
            id: project.id,
            name: project.name.clone(),
            slug: project.slug.clone(),
            canvases: project.canvases().count().await?,
        });
    }
    let unfiled = team.canvases().filter(Canvas::project_id.is_null()).count().await?;

    Ok(inertia::render(
        "Settings/Team/Projects",
        props! { projects => rows, unfiled },
    ))
}

/// Renames a project. Its slug stays, because the agent publishes against it.
pub async fn update(
    team: Team,
    mut project: Project,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<ProjectName>,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::manage, &team).await?;

    update!(project { name: form.name.trim() }).await?;

    {
        inertia.flash("toast", "Project renamed.");
        Ok(Redirect::back())
    }
}

/// Deletes a project. Its canvases stay in the team, without a project.
pub async fn destroy(
    team: Team,
    project: Project,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::manage, &team).await?;

    project.delete().await?;

    {
        inertia.flash("toast", "Project deleted. Its canvases stay in the team.");
        Ok(Redirect::back())
    }
}
