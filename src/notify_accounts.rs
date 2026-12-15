//! Which accounts' new mail notifies (Settings › an account › Notify about new mail), kept
//! in `notify_accounts.json` in the data folder. Only the desktop app has it. Every account
//! notifies unless it was made quiet here, and only while notifications are on at all.

use serde::{Deserialize, Serialize};

const FILE: &str = "notify_accounts.json";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NotifyAccounts {
    /// The accounts whose new mail posts no notification, by id.
    pub quiet: Vec<String>,
}

impl NotifyAccounts {
    /// Whether `account`'s new mail notifies (with notifications on).
    pub fn notifies(&self, account: &str) -> bool {
        !self.quiet.iter().any(|id| id == account)
    }

    /// The same with `account` notifying or quiet, of `accounts` (the accounts signed in):
    /// ids no longer among them are dropped.
    pub fn with(&self, account: &str, notify: bool, accounts: &[&str]) -> NotifyAccounts {
        let mut quiet: Vec<String> = self
            .quiet
            .iter()
            .filter(|id| *id != account)
            .cloned()
            .collect();
        if !notify {
            quiet.push(account.to_string());
        }
        NotifyAccounts { quiet }.kept_to(accounts)
    }

    /// The same for `accounts` (the accounts signed in): ids no longer among them are
    /// dropped.
    pub fn kept_to(&self, accounts: &[&str]) -> NotifyAccounts {
        let quiet = self
            .quiet
            .iter()
            .filter(|id| accounts.contains(&id.as_str()))
            .cloned()
            .collect();
        NotifyAccounts { quiet }
    }
}

pub fn load() -> NotifyAccounts {
    crate::prefs_file::load(FILE)
}

/// Blocking: call it off the main thread.
pub fn save(prefs: &NotifyAccounts) {
    crate::prefs_file::save(FILE, prefs);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACCOUNTS: [&str; 2] = ["", "b"];

    #[test]
    fn every_account_notifies_until_made_quiet() {
        let prefs: NotifyAccounts = crate::prefs_file::parse(b"not json");
        assert!(prefs.notifies("") && prefs.notifies("b"));
        let prefs = prefs.with("b", false, &ACCOUNTS);
        assert!(!prefs.notifies("b"));
        assert!(prefs.notifies(""));
        assert!(prefs.with("b", true, &ACCOUNTS).notifies("b"));
    }

    #[test]
    fn accounts_signed_out_since_are_forgotten() {
        let prefs = NotifyAccounts {
            quiet: vec!["gone".into(), "b".into()],
        };
        assert_eq!(prefs.with("", false, &ACCOUNTS).quiet, ["b", ""]);
        assert_eq!(prefs.with("", true, &ACCOUNTS).quiet, ["b"]);
    }
}
