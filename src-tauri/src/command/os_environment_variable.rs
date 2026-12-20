use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use log::info;
use tauri_plugin_opener::OpenerExt;

use crate::environment_vars::{
	EnvironmentVars, EnvironmentVarsType, get_environment_vars_manager, platform_capabilities,
};
use crate::model::Settings;

use super::*;

const MAX_BACKUP_BYTES: u64 = 20 * 1024 * 1024;

fn unsupported_platform() -> Fail {
	Fail::with_message(String::from("当前平台不支持修改系统环境变量"))
}

/// ## 获取操作系统的环境变量
/// scope: 环境变量类型，USER 或 SYSTEM
#[tauri::command]
pub async fn get_os_environment_variables(scope: String) -> SResult<HashMap<String, String>> {
	if !platform_capabilities().supports_env_read {
		return Err(unsupported_platform());
	}
	let var_type = EnvironmentVarsType::from_str(&scope)
		.map_err(|e| Fail::with_message(format!("无效的环境变量类型: {e}")))?;
	let manager = get_environment_vars_manager(&var_type);
	manager
		.inner()
		.read_envs()
		.map(Success::ok)
		.map_err(|e| Fail::with_message(format!("获取环境变量失败: {e}")))
}

/// ## 获取操作系统的环境变量键
/// scopes: 环境变量类型列表，包含 USER 和 SYSTEM
#[tauri::command]
pub async fn get_os_environment_variable_keys(scopes: Vec<String>) -> SResult<Vec<String>> {
	if !platform_capabilities().supports_env_read {
		return Err(unsupported_platform());
	}
	let mut keys = HashSet::new();
	for scope in &scopes {
		let var_type = EnvironmentVarsType::from_str(scope)
			.map_err(|e| Fail::with_message(format!("无效的环境变量类型: {e}")))?;
		let manager = get_environment_vars_manager(&var_type);
		let scope_keys = manager
			.inner()
			.get_keys()
			.map_err(|e| Fail::with_message(format!("获取环境变量键失败: {e}")))?;
		keys.extend(scope_keys);
	}
	let mut sorted_keys: Vec<String> = keys.into_iter().collect();
	sorted_keys.sort_by_key(|item| item.to_lowercase());
	Ok(Success::ok(sorted_keys))
}

/// ## 整理环境变量
/// keys: 要整理的环境变量键列表
/// scopes: 环境变量类型列表，包含 USER 和 SYSTEM
#[tauri::command]
pub async fn collate_os_environment_variables(
	keys: Vec<String>,
	scopes: Vec<String>,
) -> SResult<()> {
	if !platform_capabilities().supports_collate {
		return Err(unsupported_platform());
	}
	for scope in &scopes {
		let var_type = EnvironmentVarsType::from_str(scope)
			.map_err(|e| Fail::with_message(format!("无效的环境变量类型: {e}")))?;
		let manager = get_environment_vars_manager(&var_type);
		manager
			.inner()
			.collate(keys.clone())
			.map_err(|e| Fail::with_message(format!("整理环境变量失败: {e}")))?;
	}
	Ok(Success::ok(()))
}

/// ## 备份操作系统的环境变量
/// backup_name: 备份名称
#[tauri::command]
pub async fn backup_os_environment_variables<R: tauri::Runtime>(
	backup_name: String,
	app: tauri::AppHandle<R>,
) -> SResult<()> {
	if !platform_capabilities().supports_backup {
		return Err(unsupported_platform());
	}
	let backup_name = validate_name("备份名称", &backup_name)?;
	info!("备份操作系统环境变量: {}", backup_name);
	let settings = Settings::load_from_store(&app).map_err(|e| {
		log::error!("备份操作系统环境变量失败: 获取应用配置失败 {:?}", e);
		Fail::with_message(String::from("获取应用配置失败"))
	})?;
	let backup_dir = Path::new(&settings.get_env_backup_dir()).to_path_buf();
	fs::create_dir_all(&backup_dir)
		.map_err(|e| Fail::with_message(format!("创建备份目录失败: {e}")))?;

	let backup_time = chrono::Local::now().format("%Y%m%d%H%M%S").to_string();
	for var_type in [EnvironmentVarsType::SYSTEM, EnvironmentVarsType::USER] {
		let manager = get_environment_vars_manager(&var_type);
		let envs = manager
			.inner()
			.read_envs()
			.map_err(|e| Fail::with_message(format!("读取环境变量失败: {e}")))?;
		let envs_json = serde_json::to_string_pretty(&envs)
			.map_err(|e| Fail::with_message(format!("序列化环境变量失败: {e}")))?;
		let file_name = format!("{backup_name}_{}_{backup_time}.json", var_type.as_str());
		let backup_file_path = backup_dir.join(file_name);
		fs::write(&backup_file_path, envs_json.as_bytes())
			.map_err(|e| Fail::with_message(format!("写入备份文件失败: {e}")))?;
	}
	if let Err(e) = app
		.opener()
		.reveal_item_in_dir(backup_dir.to_string_lossy().as_ref())
	{
		log::warn!("备份成功但打开备份目录失败: {e}");
	}
	Ok(Success::ok(()))
}

/// ## 恢复操作系统的环境变量
/// backup_file: 备份文件路径
/// scope: 环境变量范围
#[tauri::command]
pub async fn recover_os_environment_variables(backup_file: String, scope: String) -> SResult<()> {
	if !platform_capabilities().supports_recover {
		return Err(unsupported_platform());
	}
	info!(
		"恢复操作系统环境变量: scope: {}, backup_file: {}",
		scope, backup_file
	);
	let var_type = EnvironmentVarsType::from_str(&scope).map_err(|e| {
		Fail::with_message(format!("恢复操作系统环境变量失败: 无效的环境变量类型 {e}"))
	})?;
	let metadata = fs::metadata(&backup_file)
		.map_err(|e| Fail::with_message(format!("打开备份文件失败: {e}")))?;
	if metadata.len() > MAX_BACKUP_BYTES {
		return Err(Fail::with_message(String::from(
			"备份文件过大，最大支持 20MB",
		)));
	}
	let bytes =
		fs::read(&backup_file).map_err(|e| Fail::with_message(format!("读取备份文件失败: {e}")))?;
	let env_map: HashMap<String, String> = serde_json::from_slice(&bytes)
		.map_err(|e| Fail::with_message(format!("备份文件格式有误: {e}")))?;
	let manager = get_environment_vars_manager(&var_type);
	let mut failures = Vec::new();
	for (key, value) in env_map.iter() {
		if let Err(e) = manager.inner().set(key, value) {
			failures.push(format!("{key}: {e}"));
		}
	}
	if failures.is_empty() {
		Ok(Success::ok(()))
	} else {
		Err(Fail::with_message(format!(
			"恢复环境变量失败: {}",
			failures.join("; ")
		)))
	}
}
