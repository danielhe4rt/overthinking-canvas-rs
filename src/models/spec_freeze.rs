use std::collections::BTreeMap;

use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::SpecProduct;

/// The scope of a release as tags by scenario anchor (`CNV-01/S1` to `@v1`). A freeze is never
/// changed: the latest one is the scope.
#[model]
pub struct SpecFreeze {
    pub id: i64,
    pub spec_product_id: i64,
    pub release: String,
    pub tags: Json<BTreeMap<String, String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub spec_product: BelongsTo<SpecProduct>,
}

#[factory(SpecFreeze)]
pub struct SpecFreezeFactory;

impl SpecFreezeFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<SpecFreeze> {
        create!(SpecFreeze {
            spec_product: SpecProduct::factory(),
            release: "v1",
            tags: Json(BTreeMap::<String, String>::new()),
        })
    }
}
