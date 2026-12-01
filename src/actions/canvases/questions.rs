use laravel::db;
use laravel::model::{create, update};
use laravel::validation::InvalidInput;

use crate::models::{Author, CanvasVersion, Question, QuestionStatus, Reply};

/// Adds a reply to a question's thread and moves the question along: the agent's reply marks it
/// `answered`, and my reply on an `answered` question opens it again. `version` is the canvas
/// version the reply talks about, such as the one the agent published to answer it. An empty
/// body or a version the canvas doesn't have fails as invalid input on that field.
pub async fn reply(
    question: &mut Question,
    author: Author,
    body: &str,
    version: Option<i64>,
) -> laravel::Result<Reply> {
    let body = body.trim();
    if body.is_empty() {
        return Err(InvalidInput::new().with("body", "The reply is empty.").into());
    }

    if let Some(number) = version {
        let version_exists = CanvasVersion::query()
            .filter(CanvasVersion::canvas_id.eq(question.canvas_id) & CanvasVersion::number.eq(number))
            .exists()
            .await?;
        if !version_exists {
            return Err(InvalidInput::new()
                .with("version", format!("v{number} does not exist in this canvas."))
                .into());
        }
    }

    let status = status_after_reply(question.status, author);

    db::transaction(async |_| {
        let reply = create!(Reply {
            question: &*question,
            author,
            body,
            version_number: version,
        })
        .await?;
        update!(question { status }).await?;

        Ok(reply)
    })
    .await
}

/// Marks a question `resolved`, from any status.
pub async fn resolve(question: &mut Question) -> laravel::Result<()> {
    update!(question {
        status: QuestionStatus::Resolved
    })
    .await?;

    Ok(())
}

/// Opens a question again, from any status.
pub async fn reopen(question: &mut Question) -> laravel::Result<()> {
    update!(question {
        status: QuestionStatus::Open
    })
    .await?;

    Ok(())
}

fn status_after_reply(current: QuestionStatus, author: Author) -> QuestionStatus {
    match (author, current) {
        (Author::Agent, _) => QuestionStatus::Answered,
        (Author::Me, QuestionStatus::Answered) => QuestionStatus::Open,
        (Author::Me, unchanged) => unchanged,
    }
}
