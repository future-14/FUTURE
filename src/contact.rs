use serde::{Deserialize, Serialize};

pub const LIMIT: usize = 20_480;

#[derive(Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Inquiry {
    pub name: String,
    pub email: String,
    pub message: String,
    pub consent: bool,
}

#[derive(Debug, Serialize)]
pub struct Reply {
    pub status: u16,
    pub message: &'static str,
}

impl Reply {
    pub fn new(status: u16, message: &'static str) -> Self {
        Self { status, message }
    }

    pub fn stored(changes: Option<usize>) -> Self {
        match changes {
            Some(1) => Self::new(201, "Message received. Thanks for getting in touch!"),
            Some(0) => Self::new(
                429,
                "Duplicate or too many messages. Please try again in 10 minutes.",
            ),
            _ => Self::new(503, "Could not save your message. Please try again later."),
        }
    }
}

// Accept standard ASCII dot-atom addresses and public DNS names.
fn valid_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    email.len() <= 254
        && (1..=64).contains(&local.len())
        && !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && local
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".!#$%&'*+/=?^_\x60{|}~-".contains(&b))
        && domain.contains('.')
        && domain.split('.').all(|part| {
            (1..=63).contains(&part.len())
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        && domain
            .rsplit('.')
            .next()
            .is_some_and(|tld| tld.len() >= 2 && tld.bytes().any(|b| b.is_ascii_alphabetic()))
}

pub fn validate(bytes: &[u8]) -> Result<Inquiry, Reply> {
    if bytes.len() > LIMIT {
        return Err(Reply::new(413, "Message too large."));
    }
    let mut data: Inquiry = serde_json::from_slice(bytes)
        .map_err(|_| Reply::new(400, "Check that all form fields are filled in."))?;
    data.name = data.name.trim().into();
    data.email = data.email.trim().into();
    data.message = data.message.trim().into();
    if !data.consent {
        return Err(Reply::new(422, "Please consent to storing the message."));
    }
    if !(1..=80).contains(&data.name.chars().count()) || data.name.chars().any(char::is_control) {
        return Err(Reply::new(422, "Use 1–80 characters for your name."));
    }
    if !valid_email(&data.email) {
        return Err(Reply::new(
            422,
            "Enter a valid email address, including the domain.",
        ));
    }
    if !(10..=3000).contains(&data.message.chars().count())
        || data
            .message
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\r' | '\n' | '\t'))
    {
        return Err(Reply::new(422, "Write a message of 10–3,000 characters."));
    }
    Ok(data)
}
