use std::sync::OnceLock;

use android_system_properties::AndroidSystemProperties;

use crate::ffi_utils::android_timezone_property_name;

pub(crate) fn get_timezone_inner() -> Result<String, crate::GetTimezoneError> {
    static PROPERTIES: OnceLock<AndroidSystemProperties> = OnceLock::new();
    PROPERTIES
        .get_or_init(AndroidSystemProperties::new)
        .get_from_cstr(android_timezone_property_name())
        .ok_or(crate::GetTimezoneError::OsError)
}
