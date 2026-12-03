use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{CanvasExport, CanvasVersion, Question, Team};
use crate::support::canvas::PersonSummary;

/// A canvas the agent published, found by its `{date}-{slug}` key. The summary columns mirror
/// the latest version's `meta`, so the list of canvases never reads a document.
#[model(route_key = "slug")]
pub struct Canvas {
    pub id: i64,
    pub team_id: Option<i64>,
    pub project_id: Option<i64>,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub date: String,
    pub kind: Option<String>,
    pub project: Option<String>,
    pub tags: Json<Vec<String>>,
    pub people: Json<Vec<PersonSummary>>,
    pub frame_count: i64,
    pub action_count: i64,
    pub has_transcript: bool,
    pub current_version: i64,
    pub thumb_path: Option<String>,
    pub thumb_dark_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub team: BelongsTo<Option<Team>>,
    #[has_many]
    pub versions: HasMany<CanvasVersion>,
    #[has_many]
    pub questions: HasMany<Question>,
    #[has_many]
    pub exports: HasMany<CanvasExport>,
}

impl Canvas {
    /// Version `number`, or the latest one when `number` is `None`.
    pub async fn find_version(&self, number: Option<i64>) -> laravel::Result<Option<CanvasVersion>> {
        let number = number.unwrap_or(self.current_version);

        self.versions().filter(CanvasVersion::number.eq(number)).first().await
    }

    /// Where the thumbnail of this canvas lives, relative to the base path.
    pub fn thumbnail_path(&self) -> String {
        format!("storage/app/thumbs/{}.png", self.storage_key())
    }

    /// Where the thumbnail of this canvas in the dark theme lives, relative to the base path.
    pub fn dark_thumbnail_path(&self) -> String {
        format!("storage/app/thumbs/{}.dark.png", self.storage_key())
    }

    /// The team that owns this canvas.
    pub async fn owner_team(&self) -> laravel::Result<Team> {
        let team = match self.team_id {
            Some(id) => Team::find(id).await?,
            None => None,
        };

        team.ok_or_else(|| laravel::Error::msg(format!("the canvas {} has no team", self.slug)))
    }

    /// The folder name that keeps this canvas apart from a canvas with the same slug in another
    /// team: `thumbs/{team}/{slug}`, `checks/{team}/{slug}`.
    pub fn storage_key(&self) -> String {
        match self.team_id {
            Some(team_id) => format!("{team_id}/{}", self.slug),
            None => self.slug.clone(),
        }
    }
}

#[factory(Canvas)]
pub struct CanvasFactory;

impl CanvasFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Canvas> {
        let tags = Json(Vec::<String>::new());
        let people = Json(Vec::<PersonSummary>::new());

        create!(Canvas {
            slug: format!("2026-12-01-{}", fake.unique().slug()),
            title: fake.sentence(),
            summary: fake.sentence(),
            date: "2026-12-01",
            tags,
            people,
            frame_count: 1,
            action_count: 0,
            has_transcript: false,
            current_version: 1,
        })
    }
}
