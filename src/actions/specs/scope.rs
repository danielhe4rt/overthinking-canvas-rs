use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{SpecFreeze, SpecProduct};

/// The scope the agent writes into the repositories: the latest freeze, and where each spec's
/// `scenarios.feature` lives in each repo.
#[derive(Clone, Debug, Serialize)]
pub struct Scope {
    pub product: String,
    pub freeze: Option<FrozenScope>,
    pub repos: Vec<RepoFeatures>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FrozenScope {
    pub release: String,
    pub created_at: Timestamp,
    pub tags: Vec<AnchorTag>,
}

#[derive(Clone, Debug, Serialize)]
pub struct AnchorTag {
    pub anchor: String,
    pub tag: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct RepoFeatures {
    pub repo: String,
    pub commit: String,
    pub features: Vec<FeatureFile>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FeatureFile {
    pub spec: String,
    pub path: String,
}

pub async fn scope(product: &SpecProduct) -> laravel::Result<Scope> {
    let freeze = product.latest_freeze().await?.map(frozen);
    let repos = product
        .latest_checks()
        .await?
        .into_iter()
        .map(|check| RepoFeatures {
            features: check
                .document
                .0
                .specs
                .iter()
                .map(|spec| FeatureFile {
                    spec: spec.id.clone(),
                    path: spec.feature_path(),
                })
                .collect(),
            repo: check.repo,
            commit: check.commit,
        })
        .collect();

    Ok(Scope {
        product: product.slug.clone(),
        freeze,
        repos,
    })
}

fn frozen(freeze: SpecFreeze) -> FrozenScope {
    FrozenScope {
        release: freeze.release,
        created_at: freeze.created_at,
        tags: freeze
            .tags
            .0
            .into_iter()
            .map(|(anchor, tag)| AnchorTag { anchor, tag })
            .collect(),
    }
}
