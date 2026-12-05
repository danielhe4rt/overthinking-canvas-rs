use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::SpecProduct;
use crate::support::specs::{CoverageMap, SpecDocument};

/// The specs of one repo at one commit, as the agent sent them, with the coverage it found.
/// A check is never rewritten: each `spec_check` adds one.
#[model]
pub struct SpecCheck {
    pub id: i64,
    pub spec_product_id: i64,
    pub repo: String,
    pub commit: String,
    pub stack: Option<String>,
    pub document: Json<SpecDocument>,
    pub coverage: Json<CoverageMap>,
    pub warnings: Json<Vec<String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub spec_product: BelongsTo<SpecProduct>,
}

#[factory(SpecCheck)]
pub struct SpecCheckFactory;

impl SpecCheckFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SpecCheck> {
        create!(SpecCheck {
            spec_product: SpecProduct::factory(),
            repo: fake.word(),
            commit: fake.alphanumeric(7),
            document: Json(SpecDocument::default()),
            coverage: Json(CoverageMap::new()),
            warnings: Json(Vec::<String>::new()),
        })
    }
}
