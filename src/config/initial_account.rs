use laravel::config::Section;

/// The account a fresh install starts with. Without an email, nothing is created.
#[derive(Debug, Clone, Section)]
pub struct InitialAccount {
    #[env("INITIAL_USER_EMAIL")]
    pub email: Option<String>,
    #[env("INITIAL_USER_PASSWORD")]
    pub password: Option<String>,
    #[env("INITIAL_USER_NAME", default = "Owner")]
    pub name: String,
}
