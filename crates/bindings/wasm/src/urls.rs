use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use diagrs::{
    plantuml::{ExpansionLimits, InputOptions, PlantUml, UrlResourceError, NOTATION},
    Application, SourceFile,
};
use serde::Serialize;
use url::{Origin, Url};
use wasm_bindgen::prelude::*;

use crate::{
    input::{Input, Source, VirtualFiles},
    render,
};

const MAX_REQUESTS: usize = 64;

pub struct UrlSnapshots {
    origins: Vec<Origin>,
    state: Mutex<Discovery>,
}

#[derive(Default)]
struct Discovery {
    pending: Option<Pending>,
    snapshots: BTreeMap<String, Result<SourceFile, UrlResourceError>>,
    bytes: usize,
    discovering: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Pending {
    url: String,
    max_bytes: usize,
}

impl UrlSnapshots {
    pub fn resolve(&self, address: &str, max_bytes: usize) -> Result<SourceFile, UrlResourceError> {
        let url = parse_url(address).ok_or(UrlResourceError::Denied)?;
        if !self.origins.contains(&url.origin()) {
            return Err(UrlResourceError::Denied);
        }
        let mut state = self.state.lock().unwrap();
        if let Some(result) = state.snapshots.get(address) {
            let file = result.clone()?;
            return if file.text().len() <= max_bytes {
                Ok(file)
            } else {
                Err(UrlResourceError::LimitExceeded)
            };
        }
        if state.snapshots.len() >= MAX_REQUESTS {
            return Err(UrlResourceError::LimitExceeded);
        }
        let remaining = ExpansionLimits::default().max_output_bytes - state.bytes;
        if state.discovering && state.pending.is_none() {
            state.pending = Some(Pending {
                url: address.to_owned(),
                max_bytes: max_bytes.min(remaining),
            });
        }
        Err(UrlResourceError::NotFound)
    }
}

fn parse_url(address: &str) -> Option<Url> {
    Url::parse(address).ok().filter(|url| {
        matches!(url.scheme(), "http" | "https")
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none()
            && url.fragment().is_none()
    })
}

/// Private glue for the browser adapter. Each async call owns its snapshots.
#[wasm_bindgen]
pub struct UrlSession {
    source: SourceFile,
    files: VirtualFiles,
    options: InputOptions,
    snapshots: Arc<UrlSnapshots>,
}

#[wasm_bindgen]
impl UrlSession {
    #[wasm_bindgen(constructor)]
    pub fn new(source: &str, options: &str, origins: &str) -> Result<UrlSession, JsError> {
        let source = super::decode::<Source>(source)?
            .into_file()
            .map_err(JsError::new)?;
        let (mut files, options) = super::decode::<Input>(options)?
            .into_options()
            .map_err(JsError::new)?;
        let origins = super::decode::<Vec<String>>(origins)?
            .iter()
            .map(|value| {
                parse_url(value)
                    .filter(|url| url.path() == "/" && url.query().is_none())
                    .map(|url| url.origin())
                    .ok_or_else(|| JsError::new("Expected an HTTP(S) origin in urlOrigins"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let snapshots = Arc::new(UrlSnapshots {
            origins,
            state: Mutex::default(),
        });
        files.urls = Some(snapshots.clone());
        Ok(Self {
            source,
            files,
            options,
            snapshots,
        })
    }

    pub fn next(&self) -> Result<JsValue, JsError> {
        if !self.options.permissions.urls || self.snapshots.origins.is_empty() {
            return Ok(JsValue::NULL);
        }
        {
            let mut state = self.snapshots.state.lock().unwrap();
            state.discovering = true;
            state.pending = None;
        }
        // Repeat the normal frontend pass after each reply. A missing include
        // can affect which request is encountered next, so expose only the
        // first unresolved URL from each pass.
        let mut app = Application::new();
        app.register_frontend(
            NOTATION,
            PlantUml::with_options(self.files.clone(), self.options),
        );
        let result = app.analyze_recovering(NOTATION, &self.source);
        let mut state = self.snapshots.state.lock().unwrap();
        state.discovering = false;
        result.map_err(|error| JsError::new(&error.message))?;
        super::encode(&state.pending)
    }

    pub fn reply(&self, status: &str, text: Option<String>) -> Result<(), JsError> {
        let mut state = self.snapshots.state.lock().unwrap();
        let pending = state
            .pending
            .take()
            .ok_or_else(|| JsError::new("No pending URL resource"))?;
        let snapshot = match (status, text) {
            ("ok", Some(text)) if text.len() <= pending.max_bytes => {
                state.bytes += text.len();
                Ok(SourceFile::new(&pending.url, text))
            }
            ("ok", Some(_)) | ("limit", _) => Err(UrlResourceError::LimitExceeded),
            ("denied", _) => Err(UrlResourceError::Denied),
            ("missing", _) => Err(UrlResourceError::NotFound),
            _ => return Err(JsError::new("Invalid URL resource result")),
        };
        state.snapshots.insert(pending.url, snapshot);
        Ok(())
    }

    pub fn inspect(&self, view: &str, schema_version: u32) -> Result<JsValue, JsError> {
        super::inspect_source(
            &self.source,
            self.application()?,
            super::decode(view)?,
            super::inspection_version(Some(schema_version))?,
        )
    }

    pub fn render(&self, block_id: u32, settings: &str) -> Result<JsValue, JsError> {
        super::render_source(
            &self.source,
            self.application()?,
            block_id,
            super::decode::<render::Settings>(settings)?,
        )
    }
}

impl UrlSession {
    fn application(&self) -> Result<Application, JsError> {
        super::configured_application(self.files.clone(), self.options)
    }
}
