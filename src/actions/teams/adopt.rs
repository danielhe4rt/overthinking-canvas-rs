use laravel::model::update;

use crate::actions::canvases::project_named;
use crate::models::{Canvas, Image, Team};

/// What `adopt` moved into the team.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Adopted {
    pub canvases: usize,
    pub images: usize,
}

/// Moves every canvas and image that has no team into `team`: the data from before teams
/// existed. Each canvas gets the project its `meta.project` names, and its thumbnail moves to
/// the team's folder.
pub async fn adopt(team: &Team) -> laravel::Result<Adopted> {
    let canvases = Canvas::query().filter(Canvas::team_id.is_null()).get().await?;
    let images = Image::query().filter(Image::team_id.is_null()).get().await?;
    let adopted = Adopted {
        canvases: canvases.len(),
        images: images.len(),
    };

    for mut canvas in canvases {
        let project = match canvas.project.clone() {
            Some(name) => project_named(team, &name).await?,
            None => None,
        };
        let old_thumbnail = canvas.thumb_path.clone();

        update!(canvas {
            team_id: team.id,
            project_id: project.map(|project| project.id),
        })
        .await?;

        if let Some(old) = old_thumbnail {
            move_thumbnail(&mut canvas, &old).await?;
        }
    }

    for mut image in images {
        update!(image { team_id: team.id }).await?;
    }

    Ok(adopted)
}

async fn move_thumbnail(canvas: &mut Canvas, old: &str) -> laravel::Result<()> {
    let base = &laravel::config().app.base_path;
    let new = canvas.thumbnail_path();
    if old == new {
        return Ok(());
    }

    let destination = base.join(&new);
    if let Some(folder) = destination.parent() {
        tokio::fs::create_dir_all(folder).await?;
    }
    let moved = tokio::fs::rename(base.join(old), &destination).await.is_ok();
    let thumb_path = moved.then_some(new);

    update!(canvas { thumb_path }).await?;

    Ok(())
}
