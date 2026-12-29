use crate::error::{Result, bad};

pub const MAX_PASSWORD: usize = 128;

pub fn clean_name(raw: &str) -> Result<&str> {
    let name = raw.trim();
    if name.is_empty() || name.chars().count() > 80 || name.chars().any(char::is_control) {
        return Err(bad("Enter your name, up to 80 characters."));
    }
    Ok(name)
}

pub fn clean_email(raw: &str) -> Result<String> {
    let email = raw.trim().to_lowercase();
    let valid = email.len() <= 254
        && !email.chars().any(|c| c.is_whitespace() || c.is_control())
        && email.split_once('@').is_some_and(|(user, domain)| {
            !user.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        });
    if valid {
        Ok(email)
    } else {
        Err(bad("Enter a valid email address, like name@example.com."))
    }
}

pub fn check_password(password: &str) -> Result<()> {
    match password.chars().count() {
        0..8 => Err(bad("Use a password with at least 8 characters.")),
        8..=MAX_PASSWORD => Ok(()),
        _ => Err(bad("Use a password with 128 characters or fewer.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails_are_cleaned_and_checked() {
        assert_eq!(
            clean_email("  Ravi@Example.COM ").unwrap(),
            "ravi@example.com"
        );
        for wrong in [
            "",
            "ravi",
            "ravi@",
            "@x.com",
            "a b@x.com",
            "a@b@c.com",
            "a@.com",
            "a@x\n.com",
        ] {
            assert!(clean_email(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn password_length_is_checked() {
        assert!(check_password("1234567").is_err());
        assert!(check_password("12345678").is_ok());
        assert!(check_password(&"x".repeat(129)).is_err());
    }
}
