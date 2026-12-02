use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "{inviter} invited you to {team} on overthinking-canvas")]
pub struct TeamInvitationMail {
    pub team: String,
    pub inviter: String,
    pub role: String,
    pub url: String,
}

/// Whether email really leaves the server, as opposed to the `log` mailer writing it to the log.
pub fn sends_email() -> bool {
    let config = laravel::config();

    config.section::<laravel::config::mail::Mail>().default != "log"
}
