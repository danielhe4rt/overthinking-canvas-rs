use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::teams;
use crate::models::{Role, Team, User};

pub struct HandleInertiaRequests;

#[derive(Serialize)]
struct SharedUser {
    id: i64,
    name: String,
    email: String,
}

#[derive(Clone, Serialize)]
struct SharedTeam {
    slug: String,
    name: String,
    personal: bool,
    role: Role,
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let teams = match &user {
            Some(user) => teams::teams_of(user)
                .await?
                .into_iter()
                .map(|(team, role)| shared_team(&team, role))
                .collect(),
            None => Vec::new(),
        };
        let current = current_team(request, &teams).cloned();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => props! {
                user => user.map(|user| SharedUser { id: user.id, name: user.name, email: user.email }),
            },
            teams => teams,
            team => current,
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

fn shared_team(team: &Team, role: Role) -> SharedTeam {
    SharedTeam {
        slug: team.slug.clone(),
        name: team.name.clone(),
        personal: team.personal,
        role,
    }
}

/// The team in the URL, when the user belongs to it.
fn current_team<'t>(request: &Request, teams: &'t [SharedTeam]) -> Option<&'t SharedTeam> {
    let slug = request.route("team")?;

    teams.iter().find(|team| team.slug == slug)
}
