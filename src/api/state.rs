use std::sync::Arc;

use reqwest::Client;

use crate::{auth, config::Settings};

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) settings: Arc<Settings>,
    pub(crate) client: Client,
    pub(crate) cache: auth::JwksCache,
}
