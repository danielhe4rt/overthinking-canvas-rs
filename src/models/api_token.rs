use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::team_invitation::token_hash;
use crate::models::{Team, User};

/// A personal token an agent sends as `Authorization: Bearer` to reach the MCP of one team.
#[model]
pub struct ApiToken {
    pub id: i64,
    pub user_id: i64,
    pub team_id: i64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub last_four: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub team: BelongsTo<Team>,
}

impl ApiToken {
    pub async fn for_plain(token: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::token_hash.eq(token_hash(token))).await
    }
}

#[factory(ApiToken)]
pub struct ApiTokenFactory;

impl ApiTokenFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ApiToken> {
        create!(ApiToken {
            user: User::factory(),
            team: Team::factory(),
            name: fake.word(),
            token_hash: token_hash(&fake.alphanumeric(40)),
            last_four: "abcd",
        })
    }
}
