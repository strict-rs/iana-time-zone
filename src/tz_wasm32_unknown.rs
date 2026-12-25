use js_sys::{Array, Intl, Object, Reflect};
use wasm_bindgen::JsValue;

/// Get the current IANA time zone from the JavaScript host.
///
/// # Errors
///
/// Returns [`crate::GetTimezoneError::OsError`] if the host provides no string time zone.
pub fn get_timezone() -> Result<String, crate::GetTimezoneError> {
    let intl = Intl::DateTimeFormat::new(&Array::new(), &Object::new()).resolved_options();
    Reflect::get(&intl, &JsValue::from_str("timeZone"))
        .ok()
        .and_then(|tz| tz.as_string())
        .ok_or(crate::GetTimezoneError::OsError)
}

#[cfg(test)]
mod tests {
    use wasm_bindgen_test::*;

    #[wasm_bindgen_test]
    fn pass() {
        let tz = crate::get_timezone().unwrap();
        console_log!("tz={:?}", tz);
    }
}
