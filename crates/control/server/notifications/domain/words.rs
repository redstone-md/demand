//! The texts of notifications: what happened, then what to do. `{name}` is what the event is about.

use super::What;
use crate::mail::Lang;

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
/// A cloud's or an agent's own words are cut to this many characters.
const MAX_REASON: usize = 300;
/// More servers of a machine are left out.
const MAX_SERVERS: usize = 5;

/// What the test button sends, and a channel gets when it is connected.
pub fn test(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Test from Demand: notifications arrive here.",
        Lang::Ru => "Проверка от Demand: уведомления будут приходить сюда.",
    }
}

impl What {
    pub(super) fn words(&self, lang: Lang) -> &'static str {
        let (en, ru) = match self {
            Self::Crashed { restart: Some(_) } => (
                "{name} crashed. Demand is starting it again (attempt {attempt} of {max}).",
                "Сервер {name} упал. Demand запускает его снова (попытка {attempt} из {max}).",
            ),
            Self::Crashed { restart: None } => (
                "{name} crashed and stays off. See what happened on its page and start it there.",
                "Сервер {name} упал и остаётся выключенным. На его странице видно, что случилось, там же его можно \
                 запустить.",
            ),
            Self::InstallFailed => (
                "{name} could not be installed and stays off. See what happened on its page and start it again there.",
                "Сервер {name} не удалось установить, он выключен. На его странице видно, что случилось, там же его \
                 можно запустить снова.",
            ),
            Self::GaveUp { .. } => (
                "{name} keeps crashing: Demand started it again {attempts} times and stopped trying. Find the cause on \
                 its page before you start it.",
                "Сервер {name} продолжает падать, Demand больше не пытается его запустить (попыток: {attempts}). Прежде чем \
                 запускать, посмотрите причину на его странице.",
            ),
            Self::NoRoom => (
                "{name} crashed and was not started again: other servers took its memory. Stop one of them, then start \
                 it.",
                "Сервер {name} упал и не был запущен снова: его память заняли другие серверы. Остановите один из них и \
                 запустите его.",
            ),
            Self::BackupFailed { .. } => (
                "The backup of {name} failed: {reason}\nIts files are still on the machine. Check the storage and back it \
                 up again.",
                "Не удалось сохранить бэкап сервера {name}: {reason}\nЕго файлы остались на машине. Проверьте хранилище \
                 и сделайте бэкап ещё раз.",
            ),
            Self::BackupBroken { .. } => (
                "The latest backup of {name} would not restore: {reason}\nBack it up again now: Demand then repairs what \
                 is damaged in the storage.",
                "Последний бэкап сервера {name} не восстановится: {reason}\nСделайте бэкап ещё раз: Demand заодно \
                 починит повреждённое в хранилище.",
            ),
            Self::CloudMachineFailed { .. } => (
                "The cloud machine {name} could not be created or started: {reason}\nCheck the cloud, then start the \
                 server again.",
                "Не удалось создать или запустить облачную машину {name}: {reason}\nПроверьте облако и запустите сервер \
                 ещё раз.",
            ),
            Self::MachineOffline { .. } => (
                "The machine {name} has been offline for {minutes} minutes. Servers were running on it: {servers}. Check \
                 its power and internet connection.",
                "Машина {name} не в сети уже {minutes} мин. На ней работали серверы: {servers}. Проверьте её питание и \
                 интернет.",
            ),
            Self::MachineBack => ("The machine {name} is online again.", "Машина {name} снова в сети."),
            Self::DiskNearlyFull { .. } => (
                "The disk of the machine {name} is nearly full: {free} GB left. Free some space, or its servers may stop \
                 saving their worlds.",
                "На машине {name} почти закончилось место: осталось {free} ГБ. Освободите место, иначе серверы могут \
                 перестать сохранять миры.",
            ),
            Self::BudgetLow { .. } => (
                "The credits of {name} are nearly used: about ${left} of ${credits} left. Once they run out, Demand \
                 creates no new machines there by itself.",
                "Кредиты {name} почти закончились: осталось около ${left} из ${credits}. Когда они закончатся, Demand \
                 перестанет сам создавать там машины.",
            ),
            Self::BudgetSpent => (
                "The credits you entered for {name} are used up or expired. Demand creates no new machines there until \
                 you enter new ones; the machines you have still cost money.",
                "Кредиты, указанные для {name}, закончились или истекли. Demand не будет создавать там машины, пока вы не \
                 укажете новые; за уже созданные машины облако продолжает брать деньги.",
            ),
            Self::PlayerJoined => (
                "Somebody wants to play on {name}, so Demand is starting it.",
                "Кто-то хочет поиграть на сервере {name}, Demand его запускает.",
            ),
            Self::ServerReady => ("{name} is ready to play.", "Сервер {name} готов, можно играть."),
        };
        match lang {
            Lang::En => en,
            Lang::Ru => ru,
        }
    }

    /// What `words` leaves open, besides the name.
    pub(super) fn values(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::Crashed { restart: Some((attempt, max)) } => {
                vec![("attempt", attempt.to_string()), ("max", max.to_string())]
            }
            Self::GaveUp { attempts } => vec![("attempts", attempts.to_string())],
            Self::BackupFailed { reason } | Self::BackupBroken { reason } | Self::CloudMachineFailed { reason } => {
                vec![("reason", reason.chars().take(MAX_REASON).collect())]
            }
            Self::MachineOffline { minutes, servers } => {
                let more = if servers.len() > MAX_SERVERS { ", …" } else { "" };
                let named = servers.iter().take(MAX_SERVERS).cloned().collect::<Vec<_>>().join(", ");
                vec![("minutes", minutes.to_string()), ("servers", named + more)]
            }
            Self::DiskNearlyFull { free_bytes } => vec![("free", format!("{:.1}", *free_bytes as f64 / GIB))],
            Self::BudgetLow { left, credits } => {
                vec![("left", format!("{left:.2}")), ("credits", format!("{credits:.2}"))]
            }
            Self::Crashed { restart: None }
            | Self::InstallFailed
            | Self::NoRoom
            | Self::MachineBack
            | Self::BudgetSpent
            | Self::PlayerJoined
            | Self::ServerReady => Vec::new(),
        }
    }
}
