use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::{Role, Team};

/// An open seat in a team for one email address. Only the SHA-256 of the link's token is stored,
/// so the database never holds a working link.
#[model]
pub struct TeamInvitation {
    pub id: i64,
    pub team_id: i64,
    pub email: String,
    pub role: Role,
    #[serde(skip)]
    pub token_hash: String,
    pub invited_by: Option<i64>,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub team: BelongsTo<Team>,
}

impl TeamInvitation {
    pub fn is_pending(&self) -> bool {
        self.accepted_at.is_none() && self.expires_at > Timestamp::from(laravel::now())
    }

    /// The invitation a link's token opens, whatever its state.
    pub async fn for_token(token: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::token_hash.eq(token_hash(token))).await
    }
}

pub fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

#[factory(TeamInvitation)]
pub struct TeamInvitationFactory;

impl TeamInvitationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TeamInvitation> {
        create!(TeamInvitation {
            team: Team::factory(),
            email: fake.unique().email(),
            role: Role::Member,
            token_hash: token_hash(&fake.alphanumeric(40)),
            expires_at: laravel::now() + std::time::Duration::from_secs(7 * 24 * 3600),
        })
    }
}
