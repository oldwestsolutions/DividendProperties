pub fn validate_email(email: &str) -> bool {
    email.contains('@') && email.contains('.') && email.len() >= 5
}

pub fn validate_password(password: &str) -> bool {
    password.len() >= 8
}
