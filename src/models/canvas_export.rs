use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Canvas;

/// A version's self-contained HTML hosted on WaifuVault, found again by the SHA-256 of the HTML
/// so the same export is never uploaded twice.
#[model]
pub struct CanvasExport {
    pub id: i64,
    pub canvas_id: i64,
    pub version_number: i64,
    pub sha256: String,
    pub url: String,
    pub token: Option<String>,
    pub size: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub canvas: BelongsTo<Canvas>,
}

#[factory(CanvasExport)]
pub struct CanvasExportFactory;

impl CanvasExportFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<CanvasExport> {
        let name = fake.unique().slug();

        create!(CanvasExport {
            canvas: Canvas::factory(),
            version_number: 1,
            sha256: format!("{:0>64}", name.replace('-', "")),
            url: format!("https://waifuvault.moe/f/{name}.html"),
            size: 2048,
        })
    }
}
