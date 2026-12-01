use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Question;

/// Who wrote a version or a reply: me, in the viewer, or the agent, through the MCP.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Author {
    Me,
    Agent,
}

/// One message in a question's thread.
#[model]
pub struct Reply {
    pub id: i64,
    pub question_id: i64,
    pub author: Author,
    pub body: String,
    pub version_number: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub question: BelongsTo<Question>,
}

#[factory(Reply)]
pub struct ReplyFactory;

impl ReplyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Reply> {
        create!(Reply {
            question: Question::factory(),
            author: Author::Me,
            body: fake.sentence(),
        })
    }
}
