use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::models::{Author, Canvas};
use crate::support::canvas::FrameChanges;

/// One published document of a canvas. Versions are never rewritten: each publish adds one.
#[model]
pub struct CanvasVersion {
    pub id: i64,
    pub canvas_id: i64,
    pub number: i64,
    pub document: Value,
    pub transcript: Option<Value>,
    pub warnings: Json<Vec<String>>,
    pub changes: FrameChanges,
    pub note: Option<String>,
    pub author: Author,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub canvas: BelongsTo<Canvas>,
}

#[factory(CanvasVersion)]
pub struct CanvasVersionFactory;

impl CanvasVersionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<CanvasVersion> {
        let document = json!({
            "meta": { "slug": fake.unique().slug(), "title": fake.sentence(), "date": "2026-12-01" },
            "frames": [{ "id": "abertura", "title": "Abertura", "body": [{ "type": "text", "text": fake.sentence() }] }],
        });
        let changes = FrameChanges {
            added: vec!["abertura".to_owned()],
            ..FrameChanges::default()
        };
        let warnings = Json(Vec::<String>::new());

        create!(CanvasVersion {
            canvas: Canvas::factory(),
            number: 1,
            document,
            warnings,
            changes,
            author: Author::Agent,
        })
    }
}
