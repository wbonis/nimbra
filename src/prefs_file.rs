//! A preference only the desktop app has, kept as a small JSON file of its own in the data
//! folder (`all_inboxes.json`, `notify_accounts.json`): read at launch, written whole.

use serde::Serialize;
use serde::de::DeserializeOwned;

/// The preference saved in `name`; the default where none is saved, or the file isn't
/// understood.
pub fn load<T: DeserializeOwned + Default>(name: &str) -> T {
    crate::window_frame::kept()
        .then(|| crate::folders::data_file(name))
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

/// What `bytes` say; the default if they say nothing understood.
pub fn parse<T: DeserializeOwned + Default>(bytes: &[u8]) -> T {
    serde_json::from_slice(bytes).unwrap_or_default()
}

/// Saves `value` in `name`, written whole or not at all. Blocking: call it off the main
/// thread.
pub fn save<T: Serialize>(name: &str, value: &T) {
    let Some(path) = crate::folders::data_file(name).filter(|_| crate::window_frame::kept()) else {
        return;
    };
    let partial = path.with_extension("json.partial");
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| serde_json::to_vec(value).map_err(std::io::Error::other))
        .and_then(|json| std::fs::write(&partial, json))
        .and_then(|()| std::fs::rename(&partial, &path));
    if written.is_err() {
        log::warn!("could not save {name}");
    }
}
