use laravel::prelude::*;

use crate::actions::canvases;
use crate::models::Question;

pub async fn store(mut question: Question) -> laravel::Result<Redirect> {
    canvases::resolve(&mut question).await?;

    Ok(Redirect::back())
}

pub async fn destroy(mut question: Question) -> laravel::Result<Redirect> {
    canvases::reopen(&mut question).await?;

    Ok(Redirect::back())
}
