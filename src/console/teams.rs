use laravel::console::{Console, command};

use crate::actions::teams;
use crate::config::initial_account::InitialAccount;
use crate::models::{Team, User};

/// Move the canvases and images from before teams existed into a team.
#[command("teams:adopt")]
pub async fn adopt(
    /// The email of the account that receives the data. Create it first at /register.
    email: String,
    /// The slug of one of the account's teams. Default: the account's personal team.
    #[arg(long)]
    team: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let email = email.trim().to_lowercase();
    let Some(user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("No account uses {email}. Sign up at /register first."));
        return Ok(1);
    };

    let team = match team {
        Some(slug) => Team::first_where(Team::slug.eq(&slug)).await?,
        None => teams::home_team(&user).await?,
    };
    let Some(team) = team else {
        console.error("The team does not exist.");
        return Ok(1);
    };
    if team.role_of(&user).await?.is_none() {
        console.error(format!("{email} is not a member of {}.", team.slug));
        return Ok(1);
    }

    let adopted = teams::adopt(&team).await?;
    console.success(format!(
        "{} canvases and {} images moved into {}.",
        adopted.canvases, adopted.images, team.slug
    ));

    Ok(0)
}

/// Create the account from INITIAL_USER_EMAIL and INITIAL_USER_PASSWORD when it does not exist,
/// and move the canvases and images without a team into its team.
#[command("accounts:ensure")]
pub async fn ensure(console: &mut Console) -> laravel::Result<u8> {
    let initial = laravel::config().section::<InitialAccount>().clone();
    let email = initial
        .email
        .as_deref()
        .map(str::trim)
        .filter(|email| !email.is_empty());
    let password = initial.password.as_deref().filter(|password| !password.is_empty());
    let (Some(email), Some(password)) = (email, password) else {
        console.info("INITIAL_USER_EMAIL or INITIAL_USER_PASSWORD is not set. Nothing to do.");
        return Ok(0);
    };

    let ensured = teams::ensure_account(&initial.name, email, password).await?;
    let state = if ensured.created { "created" } else { "already exists" };
    console.success(format!(
        "{} {state}, team {}. {} canvases and {} images moved into it.",
        ensured.user.email, ensured.team.slug, ensured.adopted.canvases, ensured.adopted.images
    ));

    Ok(0)
}
