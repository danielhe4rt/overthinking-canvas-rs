mod common;

use app::actions::canvases::{self, DocumentError, Draft};
use app::models::{Author, Canvas, CanvasVersion};
use common::{fixture_path, publish, standup};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_first_publish_creates_the_canvas(app: Application) -> laravel::Result<()> {
    let published = publish(standup()).await;

    let canvas = Canvas::first_where(Canvas::slug.eq("2026-12-01-standup"))
        .await?
        .expect("the canvas exists");
    assert_eq!(canvas.id, published.canvas.id);
    assert_eq!(canvas.current_version, 1);
    assert_eq!(canvas.title, "Stand-up 01/12");
    assert_eq!(canvas.summary, "The client queue unblocks on Thursday.");
    assert_eq!(canvas.kind.as_deref(), Some("meeting"));
    assert_eq!(canvas.project.as_deref(), Some("acme"));
    assert_eq!(canvas.frame_count, 6);
    assert_eq!(canvas.action_count, 3);
    assert!(!canvas.has_transcript);

    assert_eq!(published.version.number, 1);
    assert_eq!(published.version.author, Author::Agent);
    assert_eq!(
        published.version.changes.added,
        ["abertura", "quinta", "fila", "mensagem", "riscos", "acoes"]
    );
    assert!(published.version.changes.changed.is_empty());
    app.assert_database_count("canvas_versions", 1).await;

    Ok(())
}

#[laravel::test]
async fn publishing_the_same_date_and_slug_adds_a_version(app: Application) -> laravel::Result<()> {
    let first = publish(standup()).await;
    let mut document = standup();
    document["frames"][4]["body"][0]["items"][0]["title"] = json!("Nobody took step 2");
    document["meta"]["title"] = json!("Stand-up 01/12, revised");

    let second = canvases::publish(
        &common::studio().await,
        &Draft::new(document),
        Some("risks reviewed".to_owned()),
        Author::Me,
    )
    .await
    .expect("the second version publishes");

    assert_eq!(second.canvas.id, first.canvas.id);
    assert_eq!(second.canvas.current_version, 2);
    assert_eq!(second.canvas.title, "Stand-up 01/12, revised");
    assert_eq!(second.version.number, 2);
    assert_eq!(second.version.note.as_deref(), Some("risks reviewed"));
    assert_eq!(second.version.author, Author::Me);
    assert_eq!(second.version.changes.changed, ["riscos"]);
    assert!(second.version.changes.added.is_empty());
    assert!(second.version.changes.removed.is_empty());
    app.assert_database_count("canvases", 1).await;
    app.assert_database_count("canvas_versions", 2).await;

    Ok(())
}

#[laravel::test]
async fn an_invalid_document_writes_nothing(app: Application) {
    let mut document = standup();
    document["frames"][0]["body"][0] = json!({ "type": "banana" });

    let result = canvases::publish(&common::studio().await, &Draft::new(document), None, Author::Agent).await;

    let Err(DocumentError::Invalid(errors)) = result else {
        panic!("expected the document to be refused");
    };
    assert!(errors[0].contains("type \"banana\" unknown. Known:"), "{errors:?}");
    app.assert_database_empty("canvases").await;
    app.assert_database_empty("canvas_versions").await;
}

#[laravel::test]
async fn broken_references_are_refused(app: Application) {
    let mut document = standup();
    document["links"][0]["to"] = json!("does-not-exist");

    let result = canvases::publish(&common::studio().await, &Draft::new(document), None, Author::Agent).await;

    let Err(DocumentError::Invalid(errors)) = result else {
        panic!("expected the document to be refused");
    };
    assert_eq!(errors, ["links[0].to: frame \"does-not-exist\" does not exist"]);
    app.assert_database_empty("canvases").await;
}

#[laravel::test]
async fn a_document_from_a_path_stores_its_redacted_transcript(_app: Application) -> laravel::Result<()> {
    let draft = Draft::from_file(fixture_path("standup-transcript/canvas.json"))
        .await
        .expect("the fixture reads");

    let published = canvases::publish(&common::studio().await, &draft, None, Author::Agent)
        .await
        .expect("the document publishes");

    let version = CanvasVersion::find_or_fail(published.version.id).await?;
    let first_block = &version.transcript.expect("the transcript is stored")[0];
    assert_eq!(published.canvas.slug, "2026-12-01-standup-transcript");
    assert!(published.canvas.has_transcript);
    assert_eq!(
        first_block["lines"][2],
        json!(["", "[greetings and personal chat omitted]"])
    );
    assert!(!first_block.to_string().contains("vitamin"));

    Ok(())
}

#[laravel::test]
async fn warnings_are_kept_on_the_version(_app: Application) {
    let mut document = standup();
    document["frames"][2]["owner"] = json!("zeca");

    let published = publish(document).await;

    assert_eq!(published.warnings, ["owner \"zeca\" does not exist in people"]);
    assert_eq!(
        published.version.warnings.0,
        ["owner \"zeca\" does not exist in people"]
    );
}
