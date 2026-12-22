//! Links that send music to people without an account. See `docs/adr/013-sharing.md`.

mod share;
mod share_service;

pub use crate::domains::shares::share::{
    NewShare, Share, ShareLinks, ShareRepository, ShareSubject,
};
pub use crate::domains::shares::share_service::{MAX_SHARE_DAYS, ShareService};
