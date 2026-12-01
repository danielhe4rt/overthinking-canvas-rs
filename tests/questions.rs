mod common;

use app::actions::canvases;
use app::models::{Author, Question, QuestionStatus, Reply};
use common::{engine_payload, publish, standup};
use laravel::testing::prelude::*;
use laravel::validation::InvalidInput;

const ACTION_ANCHOR: &str = "/frames/5/body/0/items/2";

#[laravel::test]
async fn asking_pins_the_question_on_the_item(app: Application) -> laravel::Result<()> {
    let published = publish(standup()).await;

    app.post("/c/2026-12-01-standup/questions")
        .from("/c/2026-12-01-standup")
        .form([
            ("version", "1"),
            ("anchor", ACTION_ANCHOR),
            ("body", "por que ficou sem dono?"),
        ])
        .await
        .assert_redirect_back_without_errors();

    let question = Question::first_where(Question::canvas_id.eq(published.canvas.id))
        .await?
        .expect("the question is stored");
    assert_eq!(question.version_number, 1);
    assert_eq!(question.anchor, ACTION_ANCHOR);
    assert_eq!(question.frame_id, "acoes");
    assert_eq!(question.status, QuestionStatus::Open);
    assert_eq!(question.label, "Merge plan da story branch");
    assert_eq!(question.body, "por que ficou sem dono?");
    assert_eq!(question.item, standup()["frames"][5]["body"][0]["items"][2]);

    Ok(())
}

#[laravel::test]
async fn the_label_sent_by_the_viewer_wins(_app: Application) -> laravel::Result<()> {
    let published = publish(standup()).await;

    let question = canvases::ask(&published.canvas, 1, ACTION_ANCHOR, "e isso?", Some("ACM-112")).await?;

    assert_eq!(question.label, "ACM-112");

    Ok(())
}

#[laravel::test]
async fn an_anchor_that_does_not_resolve_is_invalid(app: Application) {
    publish(standup()).await;

    app.post("/c/2026-12-01-standup/questions")
        .from("/c/2026-12-01-standup")
        .form([("version", "1"), ("anchor", "/frames/99"), ("body", "cadê?")])
        .await
        .assert_redirect_back_with_errors(&["anchor"]);

    app.post("/c/2026-12-01-standup/questions")
        .json(json!({ "version": 1, "anchor": "/meta/title", "body": "cadê?" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["anchor"]);

    app.assert_database_empty("questions").await;
}

#[laravel::test]
async fn a_question_needs_a_version_of_this_canvas_and_a_body(app: Application) {
    publish(standup()).await;

    app.post("/c/2026-12-01-standup/questions")
        .json(json!({ "version": 4, "anchor": "/frames/0", "body": "oi" }))
        .await
        .assert_invalid(&["version"]);

    app.post("/c/2026-12-01-standup/questions")
        .json(json!({ "version": 1, "anchor": "/frames/0", "body": "" }))
        .await
        .assert_invalid(&["body"]);

    app.post("/c/2026-12-01-standup/questions")
        .json(json!({ "version": 1, "anchor": "/frames/0", "body": "x".repeat(4001) }))
        .await
        .assert_invalid(&["body"]);

    app.post("/c/nao-existe/questions")
        .json(json!({ "version": 1, "anchor": "/frames/0", "body": "oi" }))
        .await
        .assert_not_found();

    app.assert_database_empty("questions").await;
}

#[laravel::test]
async fn a_question_shows_up_on_a_newer_version_that_keeps_the_item(app: Application) -> laravel::Result<()> {
    let published = publish(standup()).await;
    let question = canvases::ask(&published.canvas, 1, ACTION_ANCHOR, "por que ficou sem dono?", None).await?;
    let mut second = standup();
    second["frames"][4]["title"] = json!("Riscos de novo");
    publish(second).await;

    app.get("/c/2026-12-01-standup?v=2")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Canvases/Show")
        .equals("version.number", 2)
        .has_count("versions", 2)
        .equals("questions.0.id", question.id)
        .equals("questions.0.located", true);

    let view = app.get("/c/2026-12-01-standup/view?v=2&embed=1").await;
    let payload = engine_payload(&view.assert_ok().text());
    assert_eq!(payload["badges"], json!({ "/frames/5/body/0/items/2": 1 }));

    Ok(())
}

#[laravel::test]
async fn a_question_stays_off_a_version_where_its_frame_moved(app: Application) -> laravel::Result<()> {
    let published = publish(standup()).await;
    canvases::ask(&published.canvas, 1, ACTION_ANCHOR, "por que ficou sem dono?", None).await?;
    let mut moved = standup();
    moved["frames"].as_array_mut().unwrap().swap(4, 5);
    publish(moved).await;

    app.get("/c/2026-12-01-standup?v=2")
        .await
        .assert_inertia()
        .equals("questions.0.located", false)
        .equals("questions.0.version_number", 1);
    app.get("/c/2026-12-01-standup?v=1")
        .await
        .assert_inertia()
        .equals("questions.0.located", true);

    let view = app.get("/c/2026-12-01-standup/view?v=2").await;
    assert_eq!(engine_payload(&view.text())["badges"], json!({}));

    Ok(())
}

#[laravel::test]
async fn my_reply_on_an_answered_question_opens_it_again(app: Application) -> laravel::Result<()> {
    let question = Question::factory().answered().create().await?;

    app.post(format!("/questions/{}/replies", question.id))
        .from("/perguntas")
        .form([("body", "não entendi a resposta")])
        .await
        .assert_redirect_back_without_errors();

    let question = Question::find_or_fail(question.id).await?;
    let reply = Reply::first_where(Reply::question_id.eq(question.id))
        .await?
        .expect("the reply is stored");
    assert_eq!(question.status, QuestionStatus::Open);
    assert_eq!(reply.author, Author::Me);
    assert_eq!(reply.body, "não entendi a resposta");

    Ok(())
}

#[laravel::test]
async fn my_reply_keeps_an_open_or_resolved_question_as_it_is(_app: Application) -> laravel::Result<()> {
    let mut open = Question::factory().create().await?;
    let mut resolved = Question::factory().resolved().create().await?;

    canvases::reply(&mut open, Author::Me, "mais um detalhe", None).await?;
    canvases::reply(&mut resolved, Author::Me, "obrigado", None).await?;

    assert_eq!(Question::find_or_fail(open.id).await?.status, QuestionStatus::Open);
    assert_eq!(
        Question::find_or_fail(resolved.id).await?.status,
        QuestionStatus::Resolved
    );

    Ok(())
}

#[laravel::test]
async fn the_agent_answer_marks_the_question_answered(_app: Application) -> laravel::Result<()> {
    let published = publish(standup()).await;
    let mut question = canvases::ask(&published.canvas, 1, ACTION_ANCHOR, "quem pega?", None).await?;
    publish(standup()).await;

    let reply = canvases::reply(&mut question, Author::Agent, "No minuto 14 a Ana pegou.", Some(2)).await?;

    assert_eq!(question.status, QuestionStatus::Answered);
    assert_eq!(
        Question::find_or_fail(question.id).await?.status,
        QuestionStatus::Answered
    );
    assert_eq!(reply.author, Author::Agent);
    assert_eq!(reply.version_number, Some(2));

    Ok(())
}

#[laravel::test]
async fn an_empty_answer_from_the_agent_is_invalid(app: Application) -> laravel::Result<()> {
    let mut question = Question::factory().create().await?;

    let error = canvases::reply(&mut question, Author::Agent, "   ", None)
        .await
        .expect_err("an empty answer is refused");

    let invalid = error
        .downcast_ref::<InvalidInput>()
        .expect("the error is invalid input");
    assert!(invalid.errors().contains_key("body"));
    assert_eq!(question.status, QuestionStatus::Open);
    app.assert_database_empty("replies").await;

    Ok(())
}

#[laravel::test]
async fn a_reply_about_a_version_that_does_not_exist_is_invalid(app: Application) -> laravel::Result<()> {
    let question = Question::factory().create().await?;

    app.post(format!("/questions/{}/replies", question.id))
        .json(json!({ "body": "veja a v7", "version": 7 }))
        .await
        .assert_invalid(&["version"]);

    app.post(format!("/questions/{}/replies", question.id))
        .json(json!({ "body": "" }))
        .await
        .assert_invalid(&["body"]);

    app.assert_database_empty("replies").await;

    Ok(())
}

#[laravel::test]
async fn i_resolve_and_reopen_a_question(app: Application) -> laravel::Result<()> {
    let question = Question::factory().answered().create().await?;
    let resolution = format!("/questions/{}/resolution", question.id);

    app.post(&resolution).from("/perguntas").await.assert_redirect_back();
    assert_eq!(
        Question::find_or_fail(question.id).await?.status,
        QuestionStatus::Resolved
    );

    app.delete(&resolution).from("/perguntas").await.assert_redirect_back();
    assert_eq!(Question::find_or_fail(question.id).await?.status, QuestionStatus::Open);

    app.post("/questions/999999/resolution").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_questions_page_lists_every_question_open_first(app: Application) -> laravel::Result<()> {
    let published = publish(standup()).await;
    let resolved = Question::factory().resolved().create().await?;
    let open = canvases::ask(&published.canvas, 1, ACTION_ANCHOR, "quem pega?", None).await?;

    app.get("/perguntas")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Questions/Index")
        .has_count("questions", 2)
        .equals("questions.0.id", open.id)
        .equals("questions.0.located", true)
        .equals("questions.0.canvas.slug", "2026-12-01-standup")
        .equals("questions.0.canvas.title", "Stand-up 01/12")
        .equals("questions.1.id", resolved.id)
        .equals("questions.1.status", "resolved");

    Ok(())
}
