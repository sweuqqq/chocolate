use pam::Client;
use uzers::{get_current_uid, get_user_by_uid};

pub fn auth(password: &str) -> Result<(), pam::PamError> {
    let mut client = Client::with_password("system-auth")?;

    let uid = get_current_uid();
    let user = get_user_by_uid(uid).expect("Not found user.");
    let login = user.name().to_string_lossy();

    client.conversation_mut().set_credentials(login, password);
    client.authenticate()?;

    Ok(())
}
