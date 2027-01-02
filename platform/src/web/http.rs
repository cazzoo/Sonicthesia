//! Requests through the browser's `fetch`.

use std::time::Duration;

use js_sys::{Array, Uint8Array};
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};

pub use crate::http_types::{Error, Method, Response};

#[wasm_bindgen(module = "/src/web/fetch.js")]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn fetch_request(
        method: &str,
        url: &str,
        headers: Array,
        body: Option<Uint8Array>,
        timeout_ms: f64,
        max_body: f64,
    ) -> Result<JsValue, JsValue>;
}

/// One request, as natively: any HTTP status is a response, `timeout` covers the whole
/// exchange and an answer body over `max_body` bytes is no answer. No cookies go with it,
/// nothing is read from or put in the cache, and a redirect is not followed (here it is no
/// answer at all).
pub async fn request(
    method: Method,
    url: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
    timeout: Duration,
    max_body: u64,
) -> Result<Response, Error> {
    let pairs: Array = headers
        .iter()
        .map(|(name, value)| Array::of2(&(*name).into(), &(*value).into()))
        .collect();
    let answer = fetch_request(
        method.as_str(),
        url,
        pairs,
        body.map(Uint8Array::from),
        timeout.as_millis() as f64,
        max_body as f64,
    )
    .await
    .map_err(|e| Error::Unreachable(format!("{e:?}")))?;
    let answer: Array = answer
        .dyn_into()
        .map_err(|_| Error::Unreachable("no answer".into()))?;
    let headers: Array = answer.get(1).unchecked_into();
    let headers = headers
        .iter()
        .map(|pair| {
            let pair: Array = pair.unchecked_into();
            let text = |i| pair.get(i).as_string().unwrap_or_default();
            (text(0).to_ascii_lowercase(), text(1))
        })
        .collect();
    Ok(Response {
        status: answer.get(0).as_f64().unwrap_or_default() as u16,
        headers,
        body: Uint8Array::new(&answer.get(2)).to_vec(),
    })
}
