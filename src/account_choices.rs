//! The choices on an account's settings page that the desktop app keeps for itself: which
//! accounts All inboxes lists (`all_inboxes.rs`, with the Dock badge that can follow it).

use super::*;

impl Nimbra {
    /// Whether `account` takes part in every account's `view`: Gmail's own mailboxes leave
    /// out the accounts with their own servers, and every account's inboxes (All inboxes,
    /// its split tabs) the accounts left out of All inboxes.
    pub(super) fn takes_part(&self, view: View, account: &crate::settings::AccountRef) -> bool {
        nimbra_core::listing::takes_part(view, account.kind() != AccountKind::Gmail)
            && self.all_inboxes.lists(view, &account.id)
    }

    /// The accounts in All inboxes, of those signed in and turned on.
    pub(super) fn in_all_inboxes(&self) -> impl Iterator<Item = &crate::settings::AccountRef> {
        self.settings
            .on_accounts()
            .filter(|account| self.all_inboxes.includes(&account.id))
    }

    /// The ids of the accounts signed in, in the sidebar's order.
    pub(super) fn account_ids(&self) -> Vec<&str> {
        self.settings
            .accounts
            .iter()
            .map(|a| a.id.as_str())
            .collect()
    }

    /// The ids of the accounts turned on, of those signed in.
    pub(super) fn on_account_ids(&self) -> Vec<&str> {
        self.settings.on_accounts().map(|a| a.id.as_str()).collect()
    }

    /// The choice for All inboxes kept to the accounts signed in and turned on now
    /// (`AllInboxes::kept_to`).
    pub(super) fn all_inboxes_kept(&self) -> crate::all_inboxes::AllInboxes {
        self.all_inboxes
            .kept_to(&self.account_ids(), &self.on_account_ids())
    }

    /// Settings › an account › Show in All inboxes: puts `account` in All inboxes or leaves
    /// it out (never the last one in it).
    pub(super) fn set_in_all_inboxes(
        &mut self,
        account: &str,
        included: bool,
        cx: &mut Context<Self>,
    ) {
        let next = self.all_inboxes.with(
            account,
            included,
            &self.account_ids(),
            &self.on_account_ids(),
        );
        self.set_all_inboxes(next, cx);
    }

    /// Puts `next` in place (a choice made, or a backup imported) and saves it. Every
    /// account's inboxes kept so far are listed again, the one on screen at once.
    pub(super) fn set_all_inboxes(
        &mut self,
        next: crate::all_inboxes::AllInboxes,
        cx: &mut Context<Self>,
    ) {
        if !self.keep_all_inboxes(next, cx) {
            return;
        }
        let pooled = crate::all_inboxes::pooled;
        self.cache.retain(|view, _| !pooled(*view));
        self.all_next.retain(|view, _| !pooled(*view));
        self.every_reached.retain(|view, _| !pooled(*view));
        self.all_inboxes_reached = false;
        if pooled(self.mailbox) {
            self.next_pages.remove(&self.mailbox);
            self.refresh(cx);
        }
        cx.notify();
    }

    /// Puts `next` in place and saves it, without listing anything again. Whether it
    /// changed.
    pub(super) fn keep_all_inboxes(
        &mut self,
        next: crate::all_inboxes::AllInboxes,
        cx: &mut Context<Self>,
    ) -> bool {
        if next == self.all_inboxes {
            return false;
        }
        self.all_inboxes = next.clone();
        self.pending.leave_out(next.left_out.clone());
        cx.background_spawn(async move { crate::all_inboxes::save(&next) })
            .detach();
        self.update_badge();
        true
    }

    /// Settings › Notifications › Count only All inboxes: the Dock badge counts only the
    /// accounts in All inboxes, or every account.
    pub(super) fn set_badge_follows(&mut self, follows: bool, cx: &mut Context<Self>) {
        let next = crate::all_inboxes::AllInboxes {
            badge: follows,
            ..self.all_inboxes.clone()
        };
        self.keep_all_inboxes(next, cx);
        cx.notify();
    }
}
