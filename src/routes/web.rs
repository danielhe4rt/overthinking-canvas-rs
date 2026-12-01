use laravel::prelude::*;

use crate::http::handlers::{
    canvas_export_uploads, canvas_exports, canvas_images, canvas_thumbnails, canvas_views, canvases, question_replies,
    question_resolutions, questions,
};

pub fn routes(route: &mut Router) {
    route.get("/", canvases::index);
    route.get("/c/{canvas}", canvases::show);
    route.get("/c/{canvas}/view", canvas_views::show);
    route.get("/c/{canvas}/export", canvas_exports::show);
    route.post("/c/{canvas}/export-uploads", canvas_export_uploads::store);
    route.get("/c/{canvas}/thumb.png", canvas_thumbnails::show);
    route.post("/c/{canvas}/questions", questions::store);
    route
        .post("/c/{canvas}/images", canvas_images::store)
        .middleware(canvas_images::UPLOAD_LIMIT);

    route.get("/perguntas", questions::index);
    route.post("/questions/{question}/replies", question_replies::store);
    route.post("/questions/{question}/resolution", question_resolutions::store);
    route.delete("/questions/{question}/resolution", question_resolutions::destroy);

    route.fallback(async || laravel::abort(404));
}
