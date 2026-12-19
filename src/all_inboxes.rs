//! Which accounts All inboxes lists (Settings › an account › Show in All inboxes), and
//! whether the Dock badge counts only them (Settings › Notifications), kept in
//! `all_inboxes.json` in the data folder. Only the desktop app has it, so it is not in the
//! shared settings. Every account is in All inboxes unless it was left out here.

use serde::{Deserialize, Serialize};

use crate::mail::View;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AllInboxes {
    /// The accounts left out of All inboxes (and every account's split tabs), by id.
    pub left_out: Vec<String>,
    /// The Dock badge counts only the accounts in All inboxes; off, every account.
    pub badge: bool,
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

    /// Whether the Dock badge counts `account`'s unread.
    pub fn badge_counts(&self, account: &str) -> bool {
        !self.badge || self.includes(account)
    }

    /// The same with `account` put in All inboxes or left out of it, of `signed_in` (the
    /// accounts signed in) and `on` (those of them turned on). The last account on in it is
    /// never left out: All inboxes would list nothing.
    pub fn with(
        &self,
        account: &str,
        included: bool,
        signed_in: &[&str],
        on: &[&str],
    ) -> AllInboxes {
        let mut left_out: Vec<String> = self
            .left_out
            .iter()
            .filter(|id| *id != account)
            .cloned()
            .collect();
        if !included && !self.is_last(account, on) {
            left_out.push(account.to_string());
        }
        AllInboxes {
            left_out,
            badge: self.badge,
        }
        .kept_to(signed_in, on)
    }

    /// The same for `signed_in` (the accounts signed in) and `on` (those of them turned
    /// on): ids no longer signed in are dropped, an account turned off keeps its choice, and
    /// with no account on left in All inboxes (the last one in it signed out or turned off,
    /// a backup from elsewhere), every account on is.
    pub fn kept_to(&self, signed_in: &[&str], on: &[&str]) -> AllInboxes {
        let left_out: Vec<String> = self
            .left_out
            .iter()
            .filter(|id| signed_in.contains(&id.as_str()))
            .cloned()
            .collect();
        let any_in = on.iter().any(|id| !left_out.iter().any(|out| out == id));
        let left_out = if any_in {
            left_out
        } else {
            left_out
                .into_iter()
                .filter(|id| !on.contains(&id.as_str()))
                .collect()
        };
        AllInboxes {
            left_out,
            badge: self.badge,
        }
    }

    /// Whether `account` is the only account of `on` (the accounts turned on) still in All
    /// inboxes, so it cannot be left out.
    pub fn is_last(&self, account: &str, on: &[&str]) -> bool {
        self.includes(account) && on.iter().all(|id| *id == account || !self.includes(id))
    }
}

/// Every account's inboxes: All inboxes and every account's split tabs.
pub fn pooled(view: View) -> bool {
    view.is_every() && nimbra_core::listing::inbox_like(view)
}

const FILE: &str = "all_inboxes.json";

/// The saved choice; every account in All inboxes where none is saved (or the file isn't
/// understood).
pub fn load() -> AllInboxes {
    crate::prefs_file::load(FILE)
}

/// Blocking: call it off the main thread.
pub fn save(prefs: &AllInboxes) {
    crate::prefs_file::save(FILE, prefs);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACCOUNTS: [&str; 3] = ["", "b", "c"];

    #[test]
    fn every_account_is_in_all_inboxes_until_left_out() {
        let prefs: AllInboxes = crate::prefs_file::parse(b"not json");
        assert!(ACCOUNTS.iter().all(|id| prefs.includes(id)));
        let prefs = prefs.with("b", false, &ACCOUNTS, &ACCOUNTS);
        assert!(!prefs.includes("b"));
        assert!(prefs.includes(""));
        assert!(prefs.with("b", true, &ACCOUNTS, &ACCOUNTS).includes("b"));
    }

    #[test]
    fn only_every_accounts_inboxes_leave_an_account_out() {
        let prefs = AllInboxes::default().with("b", false, &ACCOUNTS, &ACCOUNTS);
        assert!(!prefs.lists(View::ALL_INBOXES, "b"));
        assert!(!prefs.lists(View::every(View::Primary), "b"));
        assert!(prefs.lists(View::every(View::Sent), "b"));
        assert!(prefs.lists(View::Inbox, "b"));
        assert!(prefs.lists(View::ALL_INBOXES, "c"));
    }

    #[test]
    fn the_last_account_in_all_inboxes_stays_in_it() {
        let prefs = AllInboxes::default()
            .with("b", false, &ACCOUNTS, &ACCOUNTS)
            .with("c", false, &ACCOUNTS, &ACCOUNTS);
        assert!(prefs.is_last("", &ACCOUNTS));
        let prefs = prefs.with("", false, &ACCOUNTS, &ACCOUNTS);
        assert!(prefs.includes(""));
        assert_eq!(prefs.left_out, ["b", "c"]);
    }

    #[test]
    fn signing_out_the_last_account_in_all_inboxes_puts_every_one_back() {
        let prefs = AllInboxes {
            left_out: vec!["b".into(), "c".into()],
            ..Default::default()
        };
        let prefs = prefs.with("", true, &["b", "c"], &["b", "c"]);
        assert!(prefs.left_out.is_empty());
    }

    #[test]
    fn accounts_signed_out_since_are_forgotten() {
        let prefs = AllInboxes {
            left_out: vec!["gone".into(), "b".into()],
            badge: true,
        };
        let prefs = prefs.with("c", false, &ACCOUNTS, &ACCOUNTS);
        assert!(prefs.badge);
        assert_eq!(prefs.left_out, ["b", "c"]);
    }

    #[test]
    fn the_badge_counts_every_account_unless_it_follows_all_inboxes() {
        let prefs = AllInboxes::default().with("b", false, &ACCOUNTS, &ACCOUNTS);
        assert!(prefs.badge_counts("b"));
        let prefs = AllInboxes {
            badge: true,
            ..prefs
        };
        assert!(!prefs.badge_counts("b"));
        assert!(prefs.badge_counts("c"));
    }

    #[test]
    fn an_account_turned_off_does_not_keep_the_last_one_on_in_all_inboxes() {
        // "c" is signed in but turned off: "" is the last account on in All inboxes.
        let on = ["", "b"];
        let prefs = AllInboxes::default().with("b", false, &ACCOUNTS, &on);
        assert!(prefs.is_last("", &on));
        let prefs = prefs.with("", false, &ACCOUNTS, &on);
        assert!(prefs.includes(""));
    }

    #[test]
    fn an_account_turned_off_keeps_its_choice() {
        let prefs = AllInboxes {
            left_out: vec!["c".into()],
            ..Default::default()
        };
        let prefs = prefs.with("b", false, &ACCOUNTS, &["", "b"]);
        assert_eq!(prefs.left_out, ["c", "b"]);
    }

    #[test]
    fn turning_off_the_last_account_in_all_inboxes_puts_the_ones_on_back() {
        // Only "" was in, and it is now turned off: "b" comes back, "c" (off) stays out.
        let prefs = AllInboxes {
            left_out: vec!["b".into(), "c".into()],
            ..Default::default()
        };
        let prefs = prefs.kept_to(&ACCOUNTS, &["b"]);
        assert_eq!(prefs.left_out, ["c"]);
        assert!(prefs.includes("b"));
    }
}
