//! Which accounts All inboxes lists (Settings › an account › Show in All inboxes), kept in
//! `all_inboxes.json` in the data folder. Only the desktop app has it, so it is not in the
//! shared settings. Every account is in All inboxes unless it was left out here.

use serde::{Deserialize, Serialize};

use crate::mail::View;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AllInboxes {
    /// The accounts left out of All inboxes (and every account's split tabs), by id.
    pub left_out: Vec<String>,
}

impl AllInboxes {
    /// Whether `account`'s inbox is in All inboxes.
    pub fn includes(&self, account: &str) -> bool {
        !self.left_out.iter().any(|id| id == account)
    }

    /// Whether `account` takes part in `view`: every account's inboxes (All inboxes and
    /// its split tabs) leave out the accounts left out here; every other mailbox (one
    /// account's, every account's Sent, a search) has them all.
    pub fn lists(&self, view: View, account: &str) -> bool {
        !pooled(view) || self.includes(account)
    }

    /// The same with `account` put in All inboxes or left out of it, of `accounts` (the
    /// accounts signed in). The last account in it is never left out: All inboxes would
    /// list nothing.
    pub fn with(&self, account: &str, included: bool, accounts: &[&str]) -> AllInboxes {
        let mut left_out: Vec<String> = self
            .left_out
            .iter()
            .filter(|id| *id != account)
            .cloned()
            .collect();
        if !included && !self.is_last(account, accounts) {
            left_out.push(account.to_string());
        }
        AllInboxes { left_out }.kept_to(accounts)
    }

    /// The same for `accounts` (the accounts signed in): ids no longer among them are
    /// dropped, and with none of them left in All inboxes (the last one in it signed out,
    /// a backup from elsewhere), every account is.
    pub fn kept_to(&self, accounts: &[&str]) -> AllInboxes {
        let left_out: Vec<String> = self
            .left_out
            .iter()
            .filter(|id| accounts.contains(&id.as_str()))
            .cloned()
            .collect();
        let any_in = accounts
            .iter()
            .any(|id| !left_out.iter().any(|out| out == id));
        AllInboxes {
            left_out: if any_in { left_out } else { Vec::new() },
        }
    }

    /// Whether `account` is the only account of `accounts` still in All inboxes, so it
    /// cannot be left out.
    pub fn is_last(&self, account: &str, accounts: &[&str]) -> bool {
        self.includes(account)
            && accounts
                .iter()
                .all(|id| *id == account || !self.includes(id))
    }
}

/// Every account's inboxes: All inboxes and every account's split tabs.
pub fn pooled(view: View) -> bool {
    view.is_every() && nimbra_core::listing::inbox_like(view)
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("all_inboxes.json")
}

/// The saved choice; every account in All inboxes where none is saved (or the file isn't
/// understood).
pub fn load() -> AllInboxes {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

fn parse(bytes: &[u8]) -> AllInboxes {
    serde_json::from_slice(bytes).unwrap_or_default()
}

/// Saves it, written whole or not at all. Blocking: call it off the main thread.
pub fn save(prefs: &AllInboxes) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    let partial = path.with_extension("json.partial");
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| serde_json::to_vec(prefs).map_err(std::io::Error::other))
        .and_then(|json| std::fs::write(&partial, json))
        .and_then(|()| std::fs::rename(&partial, &path));
    if written.is_err() {
        log::warn!("could not save which accounts All inboxes lists");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACCOUNTS: [&str; 3] = ["", "b", "c"];

    #[test]
    fn every_account_is_in_all_inboxes_until_left_out() {
        let prefs = parse(b"not json");
        assert!(ACCOUNTS.iter().all(|id| prefs.includes(id)));
        let prefs = prefs.with("b", false, &ACCOUNTS);
        assert!(!prefs.includes("b"));
        assert!(prefs.includes(""));
        assert!(prefs.with("b", true, &ACCOUNTS).includes("b"));
    }

    #[test]
    fn only_every_accounts_inboxes_leave_an_account_out() {
        let prefs = AllInboxes::default().with("b", false, &ACCOUNTS);
        assert!(!prefs.lists(View::ALL_INBOXES, "b"));
        assert!(!prefs.lists(View::every(View::Primary), "b"));
        assert!(prefs.lists(View::every(View::Sent), "b"));
        assert!(prefs.lists(View::Inbox, "b"));
        assert!(prefs.lists(View::ALL_INBOXES, "c"));
    }

    #[test]
    fn the_last_account_in_all_inboxes_stays_in_it() {
        let prefs = AllInboxes::default()
            .with("b", false, &ACCOUNTS)
            .with("c", false, &ACCOUNTS);
        assert!(prefs.is_last("", &ACCOUNTS));
        let prefs = prefs.with("", false, &ACCOUNTS);
        assert!(prefs.includes(""));
        assert_eq!(prefs.left_out, ["b", "c"]);
    }

    #[test]
    fn signing_out_the_last_account_in_all_inboxes_puts_every_one_back() {
        let prefs = AllInboxes {
            left_out: vec!["b".into(), "c".into()],
        };
        let prefs = prefs.with("", true, &["b", "c"]);
        assert!(prefs.left_out.is_empty());
    }

    #[test]
    fn accounts_signed_out_since_are_forgotten() {
        let prefs = AllInboxes {
            left_out: vec!["gone".into(), "b".into()],
        };
        let prefs = prefs.with("c", false, &ACCOUNTS);
        assert_eq!(prefs.left_out, ["b", "c"]);
    }
}
