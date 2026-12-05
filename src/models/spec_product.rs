use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{SpecCheck, SpecDecision, SpecDecisionEvent, SpecFreeze, Team};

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
    pub decision_events: HasMany<SpecDecisionEvent>,
    #[has_many]
    pub freezes: HasMany<SpecFreeze>,
}

impl SpecProduct {
    /// The latest check of each repo, the most recent first.
    pub async fn latest_checks(&self) -> laravel::Result<Vec<SpecCheck>> {
        let mut repos = self.checks().pluck(SpecCheck::repo).await?;
        repos.sort();
        repos.dedup();

        let mut latest = Vec::with_capacity(repos.len());
        for repo in repos {
            if let Some(check) = self.latest_check(Some(&repo)).await? {
                latest.push(check);
            }
        }
        latest.sort_by_key(|check| std::cmp::Reverse(check.id));

        Ok(latest)
    }

    /// The latest check of `repo`, or the most recent check of any repo.
    pub async fn latest_check(&self, repo: Option<&str>) -> laravel::Result<Option<SpecCheck>> {
        let mut query = self.checks().order_by(SpecCheck::id.desc());
        if let Some(repo) = repo {
            query = query.filter(SpecCheck::repo.eq(repo));
        }

        query.first().await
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
