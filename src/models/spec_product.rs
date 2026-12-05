use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{SpecCheck, SpecDecision, SpecFreeze, Team};

/// A product whose specs the team reviews. Its scope (decisions and freezes) is one for every
/// repo; each repo brings its own checks.
#[model(route_key = "slug")]
pub struct SpecProduct {
    pub id: i64,
    pub team_id: i64,
    pub slug: String,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub team: BelongsTo<Team>,
    #[has_many]
    pub checks: HasMany<SpecCheck>,
    #[has_many]
    pub decisions: HasMany<SpecDecision>,
    #[has_many]
    pub freezes: HasMany<SpecFreeze>,
}

impl SpecProduct {
    /// The latest check of each repo, the most recent first.
    pub async fn latest_checks(&self) -> laravel::Result<Vec<SpecCheck>> {
        let checks = self.checks().order_by(SpecCheck::id.desc()).get().await?;
        let mut latest: Vec<SpecCheck> = Vec::new();
        for check in checks {
            if !latest.iter().any(|seen| seen.repo == check.repo) {
                latest.push(check);
            }
        }

        Ok(latest)
    }

    pub async fn latest_freeze(&self) -> laravel::Result<Option<SpecFreeze>> {
        self.freezes().order_by(SpecFreeze::id.desc()).first().await
    }
}

#[factory(SpecProduct)]
pub struct SpecProductFactory;

impl SpecProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SpecProduct> {
        create!(SpecProduct {
            team: Team::factory(),
            slug: fake.unique().slug(),
            name: fake.word(),
        })
    }
}
