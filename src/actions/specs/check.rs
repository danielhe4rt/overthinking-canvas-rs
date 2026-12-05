use laravel::db::{self, Json};
use laravel::model::{create, update};
use serde_json::Value;

use crate::actions::teams::slugify;
use crate::models::{SpecCheck, SpecProduct, Team};
use crate::support::specs::{self, SpecFile};

/// A check as the agent sends it: the files of one repo at one commit, and the coverage it found.
#[derive(Clone, Debug)]
pub struct CheckInput {
    pub product: String,
    pub product_name: Option<String>,
    pub repo: String,
    pub commit: String,
    pub stack: Option<String>,
    pub files: Vec<SpecFile>,
    pub coverage: Option<Value>,
    pub dry_run: bool,
}

/// A check that passed. On a dry run, `product` is the one that exists, if any, and nothing is
/// stored.
#[derive(Clone, Debug)]
pub struct Checked {
    pub product: Option<SpecProduct>,
    pub check: Option<SpecCheck>,
    pub specs: usize,
    pub scenarios: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug)]
pub enum CheckError {
    Invalid(Vec<String>),
    Failed(laravel::Error),
}

impl From<laravel::Error> for CheckError {
    fn from(error: laravel::Error) -> Self {
        Self::Failed(error)
    }
}

/// Parses and validates the files, and stores them as a new check of the repo. The first check
/// of a product creates it in the team. A check with any error stores nothing.
pub async fn check(team: &Team, input: CheckInput) -> Result<Checked, CheckError> {
    let slug = slugify(&input.product);
    if slug.is_empty() {
        return Err(CheckError::Invalid(vec![
            "product must be a slug such as overthinking-canvas".to_owned(),
        ]));
    }

    let (coverage, coverage_errors) = match specs::parse_coverage(input.coverage.as_ref()) {
        Ok(coverage) => (coverage, Vec::new()),
        Err(errors) => (Default::default(), errors),
    };
    let parsed = specs::parse(&input.files, &coverage);
    let errors: Vec<String> = parsed.errors.iter().cloned().chain(coverage_errors).collect();
    if !errors.is_empty() {
        return Err(CheckError::Invalid(errors));
    }

    let existing = team.spec_products().filter(SpecProduct::slug.eq(&slug)).first().await?;
    let specs = parsed.document.specs.len();
    let scenarios = parsed.document.scenario_count();
    if input.dry_run {
        return Ok(Checked {
            product: existing,
            check: None,
            specs,
            scenarios,
            warnings: parsed.warnings,
        });
    }

    let name = input.product_name.clone();
    let warnings = parsed.warnings.clone();
    let (product, check) = db::transaction(async |_| {
        let product = save_product(team, existing, &slug, name).await?;
        let check = create!(SpecCheck {
            spec_product_id: product.id,
            repo: &input.repo,
            commit: &input.commit,
            stack: input.stack.clone(),
            document: Json(parsed.document.clone()),
            coverage: Json(coverage.clone()),
            warnings: Json(warnings.clone()),
        })
        .await?;

        Ok((product, check))
    })
    .await?;

    Ok(Checked {
        product: Some(product),
        check: Some(check),
        specs,
        scenarios,
        warnings: parsed.warnings,
    })
}

async fn save_product(
    team: &Team,
    existing: Option<SpecProduct>,
    slug: &str,
    name: Option<String>,
) -> laravel::Result<SpecProduct> {
    let Some(mut product) = existing else {
        return create!(SpecProduct {
            team_id: team.id,
            slug,
            name: name.unwrap_or_else(|| slug.to_owned()),
        })
        .await;
    };

    if let Some(name) = name.filter(|name| *name != product.name) {
        update!(product { name }).await?;
    }

    Ok(product)
}
