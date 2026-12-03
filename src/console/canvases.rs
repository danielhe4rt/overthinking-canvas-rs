use laravel::console::{Console, command};

use crate::actions::canvases;
use crate::models::Canvas;

/// Take the light and dark thumbnails of every canvas again. The server must be running.
#[command("canvases:thumbnails")]
pub async fn thumbnails(console: &mut Console) -> laravel::Result<u8> {
    let mut failures = 0;

    for canvas in Canvas::query().get().await? {
        match canvases::refresh_thumbnail(canvas.id).await {
            Ok(()) => console.line(canvas.slug),
            Err(error) => {
                failures += 1;
                console.error(error.to_string());
            }
        }
    }

    Ok(u8::from(failures > 0))
}
