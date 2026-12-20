use super::*;
use crate::environment_vars::{PlatformCapabilities, platform_capabilities};

#[tauri::command]
pub async fn get_platform_capabilities() -> SResult<PlatformCapabilities> {
	Ok(Success::ok(platform_capabilities()))
}
