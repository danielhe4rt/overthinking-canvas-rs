use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{Canvas, Reply};
use crate::support::canvas::Anchor;

/// Where a question stands: the agent answers it, and I resolve or reopen it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum QuestionStatus {
    Open,
    Answered,
    Resolved,
}

/// A question pinned to an item of a canvas version through its anchor, with a snapshot of the
/// item so the agent keeps the context even after the item changes.
#[model]
pub struct Question {
    pub id: i64,
    pub canvas_id: i64,
    pub version_number: i64,
    pub anchor: String,
    pub frame_id: String,
    pub label: String,
    pub item: Value,
    pub body: String,
    #[default]
    pub status: QuestionStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub canvas: BelongsTo<Canvas>,
    #[has_many]
    pub replies: HasMany<Reply>,
}

impl Question {
    /// Whether the question shows up on a version's document (see [`Anchor::is_located_in`]).
    pub fn is_located_in(&self, document: &Value) -> bool {
        Anchor::parse(&self.anchor).is_some_and(|anchor| anchor.is_located_in(document, &self.frame_id))
    }
}

#[factory(Question)]
pub struct QuestionFactory;

impl QuestionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Question> {
        let item = json!({ "type": "text", "text": fake.sentence() });

        create!(Question {
            canvas: Canvas::factory(),
            version_number: 1,
            anchor: "/frames/0/body/0",
            frame_id: "abertura",
            label: fake.sentence(),
            item,
            body: fake.sentence(),
        })
    }

    pub fn answered(self) -> Self {
        self.state(|question, _| question.status(QuestionStatus::Answered))
    }

    pub fn resolved(self) -> Self {
        self.state(|question, _| question.status(QuestionStatus::Resolved))
    }
}
