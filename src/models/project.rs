use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Canvas, Team};

/// A group of canvases inside a team, named by the `meta.project` the agent publishes with.
#[model]
pub struct Project {
    pub id: i64,
    pub team_id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub team: BelongsTo<Team>,
    #[has_many]
    pub canvases: HasMany<Canvas>,
}

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        let name = fake.word();

        create!(Project {
            team: Team::factory(),
            slug: fake.unique().slug(),
            name,
        })
    }
}
