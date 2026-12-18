//! The texts of the emails Demand sends, in English and Russian.

use super::{Email, Lang};

/// The link that confirms a new account's address.
pub fn verify_email(lang: Lang, to: &str, name: &str, link: &str) -> Email {
    let (subject, body) = match lang {
        Lang::En => (
            "Confirm your email".to_owned(),
            format!("Hi {name},\n\nConfirm your email address:\n{link}\n\nThe link works for 24 hours."),
        ),
        Lang::Ru => (
            "Подтвердите почту".to_owned(),
            format!("Здравствуйте, {name}!\n\nПодтвердите адрес почты:\n{link}\n\nСсылка работает 24 часа."),
        ),
    };
    Email { to: to.to_owned(), subject, body }
}

/// The link that sets a new password.
pub fn reset_password(lang: Lang, to: &str, name: &str, link: &str) -> Email {
    let (subject, body) = match lang {
        Lang::En => (
            "Reset your password".to_owned(),
            format!(
                "Hi {name},\n\nSet a new password:\n{link}\n\nThe link works for one hour. If you did not ask for it, \
                 ignore this email."
            ),
        ),
        Lang::Ru => (
            "Сброс пароля".to_owned(),
            format!(
                "Здравствуйте, {name}!\n\nЗадайте новый пароль:\n{link}\n\nСсылка работает один час. Если вы её не \
                 запрашивали, просто удалите это письмо."
            ),
        ),
    };
    Email { to: to.to_owned(), subject, body }
}

/// An invite into `owner`'s team, in the language of the person who sent it.
pub fn invite(lang: Lang, to: &str, owner: &str, link: &str) -> Email {
    let (subject, body) = match lang {
        Lang::En => (
            format!("{owner} invited you to their Demand"),
            format!(
                "{owner} invited you to play on their game servers.\n\nCreate your account or sign in:\n{link}\n\nThe \
                 link works once, for 7 days."
            ),
        ),
        Lang::Ru => (
            format!("{owner} приглашает вас в свой Demand"),
            format!(
                "{owner} приглашает вас играть на своих игровых серверах.\n\nСоздайте аккаунт или войдите:\n{link}\n\n\
                 Ссылка сработает один раз в течение 7 дней."
            ),
        ),
    };
    Email { to: to.to_owned(), subject, body }
}
