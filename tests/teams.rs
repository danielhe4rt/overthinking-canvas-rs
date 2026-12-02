mod common;

use app::actions::canvases::{self, Draft};
use app::actions::images;
use app::actions::teams;
use app::mail::TeamInvitationMail;
use app::models::{Author, Canvas, Project, Role, Team, TeamInvitation, TeamMember, User};
use common::{member, publish, standup, studio};
use laravel::http::Method;
use laravel::http::client;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn person(email: &str) -> User {
    create!(User {
        name: email.split('@').next().unwrap(),
        email,
        password: "password",
    })
    .await
    .unwrap()
}

/// A second team, `acme`, with its own owner.
async fn acme() -> (Team, User) {
    let owner = person("owner@acme.test").await;
    let team = teams::create_team(&owner, "Acme", false).await.unwrap();

    (team, owner)
}

async fn join(team: &Team, user: &User, role: Role) {
    create!(TeamMember {
        team_id: team.id,
        user_id: user.id,
        role,
    })
    .await
    .unwrap();
}

fn remote_app() -> Application {
    app::testing::configure().with_env("MCP_LOCAL_FILES", "false").create()
}

async fn mcp_call(app: &Application, token: Option<&str>, tool: &str, arguments: Value) -> TestResponse {
    let request = app.post("/api/mcp").json(json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": tool, "arguments": arguments },
    }));

    match token {
        Some(token) => request.header("authorization", format!("Bearer {token}")).await,
        None => request.await,
    }
}

fn tool_json(response: &TestResponse) -> Value {
    let body = response.json();
    let text = body["result"]["content"][0]["text"]
        .as_str()
        .expect("the tool answers with text");

    serde_json::from_str(text).expect("the text is JSON")
}

#[laravel::test]
async fn signing_up_creates_the_account_and_its_personal_team(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Ana Lima"),
            ("email", "Ana@Example.com"),
            ("password", "a-long-password"),
            ("password_confirmation", "a-long-password"),
        ])
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    let user = User::first_where(User::email.eq("ana@example.com"))
        .await?
        .expect("the account exists");
    let team = teams::home_team(&user).await?.expect("the account has a team");
    assert!(team.personal);
    assert_eq!(team.slug, "ana-lima");
    assert_eq!(team.role_of(&user).await?, Some(Role::Owner));

    app.get("/").acting_as(&user).await.assert_redirect_to("/t/ana-lima");

    Ok(())
}

#[laravel::test]
async fn a_second_account_with_the_same_name_gets_its_own_slug(app: Application) -> laravel::Result<()> {
    let first = person("one@example.com").await;
    let second = person("two@example.com").await;

    let one = teams::create_team(&first, "Ana Lima", true).await?;
    let two = teams::create_team(&second, "Ana Lima", true).await?;
    let reserved = teams::create_team(&second, "Settings", false).await?;

    assert_eq!(one.slug, "ana-lima");
    assert_eq!(two.slug, "ana-lima-2");
    assert_eq!(reserved.slug, "settings-2");
    app.assert_database_count("teams", 3).await;

    Ok(())
}

#[laravel::test]
async fn logging_in_checks_the_password(app: Application) -> laravel::Result<()> {
    let user = member().await;

    app.post("/login")
        .form([("email", "owner@studio.test"), ("password", "wrong")])
        .await
        .assert_guest();
    app.post("/login")
        .form([("email", "OWNER@studio.test"), ("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_guest_is_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    publish(standup()).await;

    app.get("/").await.assert_redirect_to("/login");
    app.get("/t/studio").await.assert_redirect_to("/login");
    app.get("/t/studio/c/2026-12-01-standup")
        .await
        .assert_redirect_to("/login");
    app.get("/t/studio/c/2026-12-01-standup/view")
        .await
        .assert_redirect_to("/login");
    app.get("/t/studio/questions").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn an_outsider_gets_a_404_for_every_page_of_another_team(app: Application) -> laravel::Result<()> {
    publish(standup()).await;
    let (_, outsider) = acme().await;

    for page in [
        "/t/studio",
        "/t/studio/c/2026-12-01-standup",
        "/t/studio/c/2026-12-01-standup/view",
        "/t/studio/c/2026-12-01-standup/export",
        "/t/studio/c/2026-12-01-standup/thumb.png",
        "/t/studio/questions",
        "/t/studio/settings",
        "/t/studio/settings/members",
        "/t/studio/settings/storage",
        "/t/studio/settings/agent",
    ] {
        app.get(page).acting_as(&outsider).await.assert_not_found();
    }
    app.post("/t/studio/c/2026-12-01-standup/questions")
        .acting_as(&outsider)
        .form([
            ("anchor", "/frames/5/body/0/items/2"),
            ("body", "can I see this?"),
            ("version", "1"),
        ])
        .await
        .assert_not_found();
    app.get("/t/does-not-exist")
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.assert_database_count("questions", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_canvas_of_another_team_is_not_found_inside_my_team(app: Application) -> laravel::Result<()> {
    let (acme, owner) = acme().await;
    canvases::publish(&acme, &Draft::new(standup()), None, Author::Agent).await?;
    studio().await;
    join(&studio().await, &owner, Role::Member).await;

    app.get("/t/acme/c/2026-12-01-standup")
        .acting_as(&owner)
        .await
        .assert_ok();
    app.get("/t/studio/c/2026-12-01-standup")
        .acting_as(&owner)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn two_teams_may_use_the_same_slug_without_touching_each_other(app: Application) -> laravel::Result<()> {
    let (acme, _) = acme().await;

    let mine = publish(standup()).await;
    let theirs = canvases::publish(&acme, &Draft::new(standup()), None, Author::Agent).await?;
    let mine_again = publish(standup()).await;

    assert_ne!(mine.canvas.id, theirs.canvas.id);
    assert_eq!(theirs.version.number, 1);
    assert_eq!(mine_again.canvas.id, mine.canvas.id);
    assert_eq!(mine_again.version.number, 2);
    assert_eq!(Canvas::find_or_fail(theirs.canvas.id).await?.current_version, 1);

    app.get("/t/studio")
        .acting_as(&member().await)
        .await
        .assert_inertia()
        .has_count("canvases", 1)
        .equals("canvases.0.current_version", 2);

    Ok(())
}

#[laravel::test]
async fn the_shared_props_list_my_teams_and_the_current_one(app: Application) -> laravel::Result<()> {
    let user = member().await;
    let (acme, _) = acme().await;
    join(&acme, &user, Role::Admin).await;

    app.get("/t/acme")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("teams", 2)
        .equals("teams.0.slug", "acme")
        .equals("teams.0.role", "admin")
        .equals("team.slug", "acme")
        .equals("auth.user.email", "owner@studio.test");

    Ok(())
}

#[laravel::test]
async fn an_admin_invites_by_email_and_gets_a_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let owner = member().await;

    app.post("/t/studio/settings/invitations")
        .acting_as(&owner)
        .from("/t/studio/settings/members")
        .form([("email", "Bia@Example.com"), ("role", "admin")])
        .await
        .assert_redirect_back_without_errors();

    let invitation = TeamInvitation::first_where(TeamInvitation::email.eq("bia@example.com"))
        .await?
        .expect("the invitation is stored");
    assert_eq!(invitation.role, Role::Admin);
    assert_eq!(invitation.invited_by, Some(owner.id));
    mail.assert_sent_where::<TeamInvitationMail>(|sent| {
        sent.has_to("bia@example.com") && sent.mailable().url.contains("/invites/inv_")
    });

    Ok(())
}

#[laravel::test]
async fn a_member_cannot_invite_or_manage(app: Application) -> laravel::Result<()> {
    let team = studio().await;
    let plain = person("plain@example.com").await;
    join(&team, &plain, Role::Member).await;

    app.post("/t/studio/settings/invitations")
        .acting_as(&plain)
        .form([("email", "x@example.com"), ("role", "member")])
        .await
        .assert_forbidden();
    app.put("/t/studio/settings")
        .acting_as(&plain)
        .form([("name", "Mine now")])
        .await
        .assert_forbidden();
    app.put("/t/studio/settings/storage")
        .acting_as(&plain)
        .form([("bucket", "bkt-1")])
        .await
        .assert_forbidden();
    app.assert_database_count("team_invitations", 0).await;

    Ok(())
}

#[laravel::test]
async fn accepting_an_invite_joins_the_team_only_with_the_invited_email(app: Application) -> laravel::Result<()> {
    let team = studio().await;
    let issued = teams::invite(&team, &member().await, "bia@example.com", Role::Member).await?;
    let link = format!("/invites/{}", issued.token);
    let stranger = person("stranger@example.com").await;
    let bia = person("bia@example.com").await;

    app.get(&link)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("invitation.team", "Studio");
    app.post(&link)
        .acting_as(&stranger)
        .from(&link)
        .await
        .assert_redirect_back();
    assert_eq!(team.role_of(&stranger).await?, None);

    app.post(&link).acting_as(&bia).await.assert_redirect_to("/t/studio");
    assert_eq!(team.role_of(&bia).await?, Some(Role::Member));
    app.get("/t/studio").acting_as(&bia).await.assert_ok();

    app.post(&link).acting_as(&bia).from(&link).await.assert_redirect_back();
    app.assert_database_count("team_members", 2).await;

    Ok(())
}

#[laravel::test]
async fn an_expired_invite_does_not_open_the_team(app: Application) -> laravel::Result<()> {
    let team = studio().await;
    let issued = teams::invite(&team, &member().await, "bia@example.com", Role::Member).await?;
    let mut invitation = issued.invitation;
    update!(invitation {
        expires_at: laravel::now() - std::time::Duration::from_secs(60)
    })
    .await?;
    let bia = person("bia@example.com").await;

    let link = format!("/invites/{}", issued.token);
    app.get(&link)
        .await
        .assert_inertia()
        .equals("invitation.is_open", false);
    app.post(&link).acting_as(&bia).from(&link).await.assert_redirect_back();
    assert_eq!(team.role_of(&bia).await?, None);

    Ok(())
}

#[laravel::test]
async fn a_new_invite_for_the_same_email_replaces_the_old_link(_app: Application) -> laravel::Result<()> {
    let team = studio().await;
    let owner = member().await;

    let first = teams::invite(&team, &owner, "bia@example.com", Role::Member).await?;
    let second = teams::invite(&team, &owner, "bia@example.com", Role::Admin).await?;

    assert!(TeamInvitation::for_token(&first.token).await?.is_none());
    assert_eq!(
        TeamInvitation::for_token(&second.token)
            .await?
            .map(|invitation| invitation.role),
        Some(Role::Admin)
    );

    Ok(())
}

#[laravel::test]
async fn the_last_owner_cannot_leave_or_step_down(_app: Application) -> laravel::Result<()> {
    let team = studio().await;
    let owner = member().await;
    let mut membership = team
        .members()
        .filter(TeamMember::user_id.eq(owner.id))
        .first()
        .await?
        .expect("the owner is a member");

    let demoted = teams::change_role(&team, Role::Owner, &mut membership, Role::Admin).await;
    assert!(matches!(demoted, Err(teams::MemberError::LastOwner)));
    let removed = teams::remove(&team, Role::Owner, membership.clone()).await;
    assert!(matches!(removed, Err(teams::MemberError::LastOwner)));

    let other = person("second@example.com").await;
    join(&team, &other, Role::Owner).await;
    teams::change_role(&team, Role::Owner, &mut membership, Role::Admin).await?;
    assert_eq!(team.role_of(&owner).await?, Some(Role::Admin));

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_touch_an_owner_or_make_one(_app: Application) -> laravel::Result<()> {
    let team = studio().await;
    let plain = person("plain@example.com").await;
    join(&team, &plain, Role::Member).await;
    let mut plain_membership = team
        .members()
        .filter(TeamMember::user_id.eq(plain.id))
        .first()
        .await?
        .unwrap();
    let owner_membership = team
        .members()
        .filter(TeamMember::role.eq(Role::Owner))
        .first()
        .await?
        .unwrap();

    let promoted = teams::change_role(&team, Role::Admin, &mut plain_membership, Role::Owner).await;
    assert!(matches!(promoted, Err(teams::MemberError::OwnersOnly)));
    let removed = teams::remove(&team, Role::Admin, owner_membership).await;
    assert!(matches!(removed, Err(teams::MemberError::OwnersOnly)));

    teams::change_role(&team, Role::Admin, &mut plain_membership, Role::Admin).await?;
    assert_eq!(team.role_of(&plain).await?, Some(Role::Admin));

    Ok(())
}

#[laravel::test]
async fn a_member_leaves_and_loses_access_and_tokens(app: Application) -> laravel::Result<()> {
    let team = studio().await;
    let plain = person("plain@example.com").await;
    join(&team, &plain, Role::Member).await;
    let issued = teams::issue_token(&plain, &team, "laptop").await?;
    let membership = team
        .members()
        .filter(TeamMember::user_id.eq(plain.id))
        .first()
        .await?
        .unwrap();

    app.delete(format!("/t/studio/settings/members/{}", membership.id))
        .acting_as(&plain)
        .await
        .assert_redirect_to("/");

    app.get("/t/studio").acting_as(&plain).await.assert_not_found();
    assert!(teams::resolve_token(&issued.plain).await?.is_none());
    app.assert_database_count("api_tokens", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_personal_team_cannot_be_deleted_but_a_shared_one_can(app: Application) -> laravel::Result<()> {
    let user = member().await;
    let personal = teams::create_team(&user, "Just me", true).await?;

    app.delete(format!("/t/{}/settings", personal.slug))
        .acting_as(&user)
        .await
        .assert_forbidden();
    publish(standup()).await;
    app.delete("/t/studio/settings")
        .acting_as(&user)
        .await
        .assert_redirect_to("/");

    assert!(Team::first_where(Team::slug.eq("studio")).await?.is_none());
    app.assert_database_count("canvases", 0).await;

    Ok(())
}

#[laravel::test]
async fn meta_project_files_the_canvas_under_a_project_of_the_team(app: Application) -> laravel::Result<()> {
    let (acme, _) = acme().await;
    let mut document = standup();
    document["meta"]["project"] = json!("Onboarding Rework");

    let mine = publish(document.clone()).await;
    let theirs = canvases::publish(&acme, &Draft::new(document.clone()), None, Author::Agent).await?;
    publish(document).await;

    let studio = studio().await;
    let projects = studio.projects().get().await?;
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].slug, "onboarding-rework");
    assert_eq!(
        Canvas::find_or_fail(mine.canvas.id).await?.project_id,
        Some(projects[0].id)
    );
    assert_ne!(theirs.canvas.project_id, Some(projects[0].id));
    app.assert_database_count("projects", 2).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_project_keeps_its_canvases_in_the_team(app: Application) -> laravel::Result<()> {
    let mut document = standup();
    document["meta"]["project"] = json!("Onboarding");
    let published = publish(document).await;
    let project = Project::first_where(Project::slug.eq("onboarding")).await?.unwrap();

    app.put(format!("/t/studio/settings/projects/{}", project.id))
        .acting_as(&member().await)
        .from("/t/studio/settings/projects")
        .form([("name", "Onboarding 2027")])
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(Project::find_or_fail(project.id).await?.name, "Onboarding 2027");

    app.delete(format!("/t/studio/settings/projects/{}", project.id))
        .acting_as(&member().await)
        .from("/t/studio/settings/projects")
        .await
        .assert_redirect_back();

    let canvas = Canvas::find_or_fail(published.canvas.id).await?;
    assert_eq!(canvas.project_id, None);
    assert_eq!(canvas.team_id, Some(studio().await.id));

    Ok(())
}

#[laravel::test]
async fn a_project_of_another_team_is_not_found(app: Application) -> laravel::Result<()> {
    let (acme, _) = acme().await;
    let theirs = create!(Project {
        team_id: acme.id,
        name: "Secret",
        slug: "secret",
    })
    .await?;

    app.delete(format!("/t/studio/settings/projects/{}", theirs.id))
        .acting_as(&member().await)
        .await
        .assert_not_found();
    app.assert_database_count("projects", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_bucket_is_checked_with_waifuvault_and_stored_encrypted(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "waifuvault.test/rest/bucket/get",
            json!({ "token": "bkt-team-9f2c", "files": [{ "url": "https://x" }] }),
        )
        .with(
            "waifuvault.test/rest/bkt-team-9f2c",
            json!({ "token": "file-1", "url": "https://waifuvault.moe/f/1/a.png" }),
        )
        .prevent_stray_requests();

    app.put("/t/studio/settings/storage")
        .acting_as(&member().await)
        .from("/t/studio/settings/storage")
        .form([("bucket", " bkt-team-9f2c ")])
        .await
        .assert_redirect_back_without_errors();

    let team = studio().await;
    assert_eq!(team.bucket(), Some("bkt-team-9f2c"));
    assert_eq!(team.bucket_hint().as_deref(), Some("9f2c"));
    app.assert_database_missing("teams", json!({ "waifuvault_bucket": "bkt-team-9f2c" }))
        .await;
    http.assert_sent(|request| {
        request.method() == Method::POST && request.url() == "https://waifuvault.test/rest/bucket/get"
    });

    images::upload(&team, common::png(2, 2, 10), "a.png", Author::Me)
        .await
        .unwrap();
    http.assert_sent(|request| {
        request.method() == Method::PUT && request.url() == "https://waifuvault.test/rest/bkt-team-9f2c"
    });

    Ok(())
}

#[laravel::test]
async fn a_bucket_waifuvault_does_not_know_is_refused(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "waifuvault.test/rest/bucket/get",
            client::response().status(400).body("bucket not found"),
        )
        .prevent_stray_requests();

    app.put("/t/studio/settings/storage")
        .acting_as(&member().await)
        .from("/t/studio/settings/storage")
        .form([("bucket", "nope")])
        .await
        .assert_redirect_back_with_errors(&["bucket"]);
    assert_eq!(studio().await.bucket(), None);

    Ok(())
}

#[laravel::test]
async fn the_same_image_in_two_teams_is_uploaded_once_per_team(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "waifuvault.test/*",
            json!({ "token": "file-1", "url": "https://waifuvault.moe/f/1/a.png" }),
        )
        .prevent_stray_requests();
    let (acme, _) = acme().await;
    let studio = studio().await;

    let mine = images::upload(&studio, common::png(2, 2, 10), "a.png", Author::Me)
        .await
        .unwrap();
    let theirs = images::upload(&acme, common::png(2, 2, 10), "a.png", Author::Me)
        .await
        .unwrap();
    let mine_again = images::upload(&studio, common::png(2, 2, 10), "a.png", Author::Me)
        .await
        .unwrap();

    assert!(!theirs.reused);
    assert!(mine_again.reused);
    assert_eq!(mine_again.image.id, mine.image.id);
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test(app = remote_app)]
async fn a_remote_mcp_request_needs_a_token(app: Application) -> laravel::Result<()> {
    studio().await;

    let refused = mcp_call(&app, None, "canvas_list", json!({})).await;
    refused.assert_unauthorized();
    refused.assert_header("www-authenticate", "Bearer realm=\"overthinking-canvas\"");
    mcp_call(&app, Some("oc_not-a-real-token"), "canvas_list", json!({}))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test(app = remote_app)]
async fn a_token_publishes_into_its_own_team_only(app: Application) -> laravel::Result<()> {
    let (acme, acme_owner) = acme().await;
    publish(standup()).await;
    let issued = teams::issue_token(&acme_owner, &acme, "claude").await?;
    assert!(issued.plain.starts_with("oc_"));
    assert_eq!(issued.token.last_four, &issued.plain[issued.plain.len() - 4..]);

    let listed = mcp_call(&app, Some(&issued.plain), "canvas_list", json!({})).await;
    assert_eq!(tool_json(&listed), json!([]));

    let mut document = standup();
    document["meta"]["slug"] = json!("acme-kickoff");
    let published = mcp_call(
        &app,
        Some(&issued.plain),
        "canvas_publish",
        json!({ "document": document }),
    )
    .await;
    let result = tool_json(&published);
    assert_eq!(result["url"], "http://127.0.0.1:8090/t/acme/c/2026-12-01-acme-kickoff");

    let canvas = Canvas::first_where(Canvas::slug.eq("2026-12-01-acme-kickoff"))
        .await?
        .unwrap();
    assert_eq!(canvas.team_id, Some(acme.id));
    let other_team = mcp_call(
        &app,
        Some(&issued.plain),
        "canvas_get",
        json!({ "slug": "2026-12-01-standup" }),
    )
    .await;
    assert_eq!(
        tool_json(&other_team)["error"],
        "the canvas \"2026-12-01-standup\" does not exist. See canvas_list."
    );

    Ok(())
}

#[laravel::test(app = remote_app)]
async fn a_remote_agent_cannot_use_server_paths(app: Application) -> laravel::Result<()> {
    let team = studio().await;
    publish(standup()).await;
    let issued = teams::issue_token(&member().await, &team, "claude").await?;

    let path = mcp_call(
        &app,
        Some(&issued.plain),
        "canvas_validate",
        json!({ "path": "/etc/passwd" }),
    )
    .await;
    assert_eq!(
        tool_json(&path)["error"],
        "path names a file on the server, which a remote agent cannot use. Leave it out."
    );
    let write = mcp_call(
        &app,
        Some(&issued.plain),
        "canvas_get",
        json!({ "slug": "2026-12-01-standup", "write_to": "/tmp/x" }),
    )
    .await;
    assert!(
        tool_json(&write)["error"]
            .as_str()
            .unwrap()
            .starts_with("write_to names a file")
    );

    let link = mcp_call(
        &app,
        Some(&issued.plain),
        "canvas_export",
        json!({ "slug": "2026-12-01-standup" }),
    )
    .await;
    let url = tool_json(&link)["url"].as_str().unwrap().to_owned();
    assert!(url.starts_with("http://127.0.0.1:8090/t/studio/c/2026-12-01-standup/export?v=1&expires="));
    assert!(url.contains("&signature="));

    Ok(())
}

#[laravel::test(app = remote_app)]
async fn a_remote_publish_takes_the_transcript_inline(app: Application) -> laravel::Result<()> {
    let team = studio().await;
    let issued = teams::issue_token(&member().await, &team, "claude").await?;
    let document: Value =
        serde_json::from_slice(&std::fs::read(common::fixture_path("standup-transcript/canvas.json")).unwrap())
            .unwrap();
    let transcript =
        std::fs::read_to_string(common::fixture_path("standup-transcript/sources/transcript.txt")).unwrap();

    let without = mcp_call(
        &app,
        Some(&issued.plain),
        "canvas_validate",
        json!({ "document": document }),
    )
    .await;
    assert_eq!(tool_json(&without)["ok"], false);

    let published = mcp_call(
        &app,
        Some(&issued.plain),
        "canvas_publish",
        json!({ "document": document, "transcript": transcript }),
    )
    .await;
    assert_eq!(tool_json(&published)["version"], 1);
    let canvas = Canvas::first_where(Canvas::has_transcript.eq(true))
        .await?
        .expect("the transcript was stored");
    assert_eq!(canvas.team_id, Some(team.id));

    Ok(())
}

#[laravel::test]
async fn a_signed_link_opens_the_view_without_a_session(app: Application) -> laravel::Result<()> {
    publish(standup()).await;
    let team = studio().await;

    let signed = laravel::url::temporary_signed_route(
        app::http::handlers::canvas_views::show,
        5.minutes(),
        vec![
            ("team", team.slug.clone()),
            ("canvas", "2026-12-01-standup".to_owned()),
            ("v", "1".to_owned()),
        ],
    )?;
    let path = signed.trim_start_matches("http://127.0.0.1:8090");

    app.get(path).await.assert_ok();
    app.get(path.replace("v=1", "v=2")).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn my_tokens_are_listed_per_team_and_only_i_can_revoke_them(app: Application) -> laravel::Result<()> {
    let team = studio().await;
    let owner = member().await;
    let plain = person("plain@example.com").await;
    join(&team, &plain, Role::Member).await;
    let mine = teams::issue_token(&owner, &team, "laptop").await?;
    teams::issue_token(&plain, &team, "theirs").await?;

    app.get("/t/studio/settings/agent")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("tokens", 1)
        .equals("tokens.0.name", "laptop")
        .equals("mcp_url", "http://127.0.0.1:8090/api/mcp");

    app.delete(format!("/t/studio/settings/agent/{}", mine.token.id))
        .acting_as(&plain)
        .await
        .assert_not_found();
    app.delete(format!("/t/studio/settings/agent/{}", mine.token.id))
        .acting_as(&owner)
        .from("/t/studio/settings/agent")
        .await
        .assert_redirect_back();
    assert!(teams::resolve_token(&mine.plain).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn adopting_moves_the_data_from_before_teams_into_a_team(app: Application) -> laravel::Result<()> {
    let mut legacy = Canvas::factory().create().await?;
    update!(legacy {
        project: Some("Legacy Ops".to_owned())
    })
    .await?;
    app::models::Image::factory().create().await?;
    studio().await;

    app.command("teams:adopt nobody@example.com").await.assert_failed();
    app.command("teams:adopt OWNER@studio.test --team=studio")
        .await
        .assert_successful()
        .assert_error_output_contains("1 canvases and 1 images moved into studio.");

    let legacy = Canvas::find_or_fail(legacy.id).await?;
    let team = studio().await;
    assert_eq!(legacy.team_id, Some(team.id));
    let project = Project::first_where(Project::slug.eq("legacy-ops"))
        .await?
        .expect("the project exists");
    assert_eq!(legacy.project_id, Some(project.id));
    app.assert_database_missing("images", json!({ "team_id": null })).await;

    app.command("teams:adopt owner@studio.test --team=studio")
        .await
        .assert_successful()
        .assert_error_output_contains("0 canvases and 0 images");

    Ok(())
}

fn app_with_initial_account() -> Application {
    app::testing::configure()
        .with_env("INITIAL_USER_EMAIL", "First@Example.com")
        .with_env("INITIAL_USER_PASSWORD", "password")
        .with_env("INITIAL_USER_NAME", "First Owner")
        .create()
}

#[laravel::test(app = app_with_initial_account)]
async fn the_initial_account_is_created_once_and_keeps_the_data(app: Application) -> laravel::Result<()> {
    let legacy = Canvas::factory().create().await?;

    app.command("accounts:ensure")
        .await
        .assert_successful()
        .assert_error_output_contains("first@example.com created, team first-owner. 1 canvases");

    let mut user = User::first_where(User::email.eq("first@example.com"))
        .await?
        .expect("the account exists");
    let team = teams::home_team(&user).await?.expect("the account has a team");
    assert!(team.personal);
    assert_eq!(Canvas::find_or_fail(legacy.id).await?.team_id, Some(team.id));
    app.post("/login")
        .form([("email", "first@example.com"), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    update!(user {
        password: "changed-password"
    })
    .await?;
    app.command("accounts:ensure")
        .await
        .assert_successful()
        .assert_error_output_contains("already exists");
    app.assert_database_count("users", 1).await;
    app.assert_database_count("teams", 1).await;
    app.post("/login")
        .form([("email", "first@example.com"), ("password", "changed-password")])
        .await
        .assert_authenticated();

    Ok(())
}

#[laravel::test]
async fn without_an_initial_account_nothing_is_created(app: Application) {
    app.command("accounts:ensure").await.assert_successful();
    app.assert_database_count("users", 0).await;
}
