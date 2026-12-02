use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Author;

/// An image hosted on WaifuVault, found again by the SHA-256 of its bytes so the same file is
/// never uploaded twice.
#[model]
pub struct Image {
    pub id: i64,
    pub team_id: Option<i64>,
    pub sha256: String,
    pub url: String,
    pub token: Option<String>,
    pub filename: String,
    pub mime: String,
    pub size: i64,
    pub width: i64,
    pub height: i64,
    pub uploaded_by: Author,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Image)]
pub struct ImageFactory;

impl ImageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Image> {
        let name = fake.unique().slug();

        create!(Image {
            sha256: format!("{:0>64}", name.replace('-', "")),
            url: format!("https://waifuvault.moe/f/{name}.png"),
            filename: format!("{name}.png"),
            mime: "image/png",
            size: 1024,
            width: 1440,
            height: 900,
            uploaded_by: Author::Agent,
        })
    }
}
