use laravel::prelude::*;

use crate::actions::canvases;
use crate::models::{Author, Question};

#[laravel::input]
#[validate(anyone)]
pub struct NewReply {
    #[validate(required, max_length(4000))]
    pub body: String,
    #[validate(min_value(1))]
    pub version: Option<i64>,
}

pub async fn store(mut question: Question, Valid(input): Valid<NewReply>) -> laravel::Result<Redirect> {
    canvases::reply(&mut question, Author::Me, &input.body, input.version).await?;

    Ok(Redirect::back())
}
