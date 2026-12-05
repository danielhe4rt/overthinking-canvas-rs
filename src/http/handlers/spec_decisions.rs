use laravel::auth::Auth;
use laravel::prelude::*;

use crate::actions::specs;
use crate::models::{OutReason, SpecProduct, User, Verdict};

#[laravel::input]
#[validate(authenticated)]
pub struct NewDecision {
    #[validate(
        required,
        max_length(64),
        regex(r"\A[A-Z][A-Z0-9]*-[0-9]+/S[0-9]+\z").message("The anchor must name a scenario, such as CNV-01/S2.")
    )]
    pub anchor: String,
    pub verdict: Option<Verdict>,
    pub reason: Option<OutReason>,
    #[validate(max_length(4000))]
    pub note: Option<String>,
}

/// Sets, changes or clears (`verdict` null) the verdict of one scenario of the product.
pub async fn store(
    spec_product: SpecProduct,
    auth: Auth<User>,
    Valid(input): Valid<NewDecision>,
) -> laravel::Result<Redirect> {
    let user = auth.user().await?.or_abort(401)?;
    specs::decide(
        &spec_product,
        &user,
        &input.anchor,
        input.verdict,
        input.reason,
        input.note,
    )
    .await?;

    Ok(Redirect::back())
}
