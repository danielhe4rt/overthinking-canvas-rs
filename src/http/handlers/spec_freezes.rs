use laravel::inertia::Inertia;
use laravel::prelude::*;

use crate::actions::specs;
use crate::models::SpecProduct;

#[laravel::input]
#[validate(authenticated)]
pub struct NewFreeze {
    #[validate(
        required,
        max_length(32),
        regex(r"\Av[0-9]+\z").message("The release must be v and a number, such as v1.")
    )]
    pub release: String,
}

/// Freezes the scope of the product as the tags of `release`. Refused while a doubt is open.
pub async fn store(
    spec_product: SpecProduct,
    inertia: Inertia,
    Valid(input): Valid<NewFreeze>,
) -> laravel::Result<Redirect> {
    let freeze = specs::freeze(&spec_product, &input.release).await?;

    {
        inertia.flash("toast", format!("Scope {} frozen", freeze.release));
        Ok(Redirect::back())
    }
}
