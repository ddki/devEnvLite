use std::fs;
use std::path::Path;
use std::time::Duration;

use super::*;
use crate::AppState;
use crate::environment_vars::{
	EnvironmentVars, EnvironmentVarsType, get_environment_vars_manager, platform_capabilities,
};
use crate::model::{EnvConfig, Settings};
use crate::service::{MutationsService, QueriesService, TransactionService};
use tauri::State;
use tauri_plugin_opener::OpenerExt;

const MAX_IMPORT_BYTES: usize = 5 * 1024 * 1024;

fn sanitize_file_name(name: &str) -> String {
	let cleaned: String = name
		.chars()
		.map(|c| {
			if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() {
				'_'
			} else {
				c
			}
		})
		.collect();
	let trimmed = cleaned.trim().trim_matches('.').to_string();
	if trimmed.is_empty() {
		String::from("config")
	} else {
		trimmed
	}
}

fn validate_scope(scope: &str) -> Result<(), Fail> {
	EnvironmentVarsType::from_str(scope)
		.map(|_| ())
		.map_err(|_| Fail::with_message(String::from("环境变量作用域有误，应为 user 或 system")))
}

fn validate_config(config: &EnvConfig) -> Result<(), Fail> {
	validate_scope(&config.scope)?;
	for group in config.groups.iter().flatten() {
		validate_name("分组名称", &group.name)?;
		for variable in group.variables.iter().flatten() {
			validate_env_key(&variable.key)?;
		}
	}
	Ok(())
}

async fn check_name_available(
	db: &sea_orm::DatabaseConnection,
	name: &str,
	exclude_id: Option<String>,
) -> Result<(), Fail> {
	let exists = QueriesService::list_env_configs_by_name(db, exclude_id, name.to_string())
		.await
		.map_err(|e| Fail::with_message(format!("检查配置名称失败: {e}")))?;
	if !exists.is_empty() {
		return Err(Fail::with_message(format!("配置名称 {name} 已存在")));
	}
	Ok(())
}

fn config_scope_and_entries(
	config: &EnvConfig,
) -> Result<(EnvironmentVarsType, Vec<(String, String)>), Fail> {
	let var_type = EnvironmentVarsType::from_str(&config.scope)
		.map_err(|_| Fail::with_message(format!("配置 {} 的环境变量作用域有误", config.name)))?;
	let entries = config
		.flatten_variables()
		.into_iter()
		.map(|variable| (variable.key, variable.value))
		.collect();
	Ok((var_type, entries))
}

fn apply_config_variables(config: &EnvConfig) -> Result<(), Fail> {
	let (var_type, entries) = config_scope_and_entries(config)?;
	let manager = get_environment_vars_manager(&var_type);
	manager
		.inner()
		.set_many(&entries)
		.map_err(|e| Fail::with_message(format!("应用配置 {} 失败: {e}", config.name)))
}

#[tauri::command]
pub async fn list_env_configs(state: State<'_, AppState>) -> SResult<Vec<EnvConfig>> {
	let db_conn = state.db_conn.clone();
	match QueriesService::list_env_configs(&db_conn).await {
		Ok(models) => {
			let configs: Vec<EnvConfig> = models.into_iter().map(EnvConfig::from).collect();
			Ok(Success::ok(configs))
		}
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn get_env_config(id: String, state: State<'_, AppState>) -> SResult<EnvConfig> {
	let db_conn = state.db_conn.clone();
	match QueriesService::get_env_config(&db_conn, id).await {
		Ok(Some(model)) => Ok(Success::ok(EnvConfig::from(model))),
		Ok(None) => Err(Fail::new("404", String::from("没有找到配置"))),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn get_env_config_with_groups(
	id: String,
	state: State<'_, AppState>,
) -> SResult<EnvConfig> {
	let db_conn = state.db_conn.clone();
	match QueriesService::get_env_config_with_groups(&db_conn, id).await {
		Ok(Some(config)) => Ok(Success::ok(config)),
		Ok(None) => Err(Fail::new("404", String::from("没有找到配置"))),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn create_env_config(config: EnvConfig, state: State<'_, AppState>) -> SResult<String> {
	let mut config = config;
	config.name = validate_name("配置名称", &config.name)?;
	validate_scope(&config.scope)?;
	let db_conn = state.db_conn.clone();
	check_name_available(&db_conn, &config.name, None).await?;
	config.id = String::default();
	match MutationsService::create_env_config(&db_conn, EnvConfig::into(config)).await {
		Ok(result) => Ok(Success::ok(result)),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn update_env_config(config: EnvConfig, state: State<'_, AppState>) -> SResult<()> {
	let mut config = config;
	if config.id.trim().is_empty() {
		return Err(Fail::with_message(String::from("缺失配置唯一标识")));
	}
	config.name = validate_name("配置名称", &config.name)?;
	validate_scope(&config.scope)?;
	let db_conn = state.db_conn.clone();
	check_name_available(&db_conn, &config.name, Some(config.id.clone())).await?;
	match MutationsService::update_env_config(&db_conn, EnvConfig::into(config)).await {
		Ok(_) => Ok(Success::ok(())),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn delete_env_config(id: String, state: State<'_, AppState>) -> SResult<()> {
	let db_conn = state.db_conn.clone();
	match TransactionService::delete_env_config(&db_conn, id).await {
		Ok(_) => Ok(Success::ok(())),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn create_env_config_transaction(
	mut config: EnvConfig,
	state: State<'_, AppState>,
) -> SResult<String> {
	config.name = validate_name("配置名称", &config.name)?;
	validate_config(&config)?;
	let db_conn = state.db_conn.clone();
	check_name_available(&db_conn, &config.name, None).await?;
	match TransactionService::create_env_config(&db_conn, EnvConfig::into(config)).await {
		Ok(result) => Ok(Success::ok(result)),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn delete_env_config_transaction(id: String, state: State<'_, AppState>) -> SResult<()> {
	let db_conn = state.db_conn.clone();
	match TransactionService::delete_env_config(&db_conn, id).await {
		Ok(_) => Ok(Success::ok(())),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn check_variable_key_exists_in_config(
	group_id: String,
	exclude_variable_id: Option<String>,
	key: String,
	state: State<'_, AppState>,
) -> SResult<bool> {
	let db_conn = state.db_conn.clone();
	let group = QueriesService::get_variable_group(&db_conn, group_id)
		.await
		.map_err(|e| {
			log::error!("检查变量名是否存在在配置中失败: {:?}", e);
			Fail::with_message(String::from("未获取到分组信息"))
		})?
		.ok_or_else(|| Fail::new("404", String::from("没有找到分组")))?;
	match QueriesService::get_env_config_with_groups(&db_conn, group.config_id).await {
		Ok(Some(config)) => {
			let key_exists = config
				.groups
				.iter()
				.flatten()
				.flat_map(|group| group.variables.iter().flatten())
				.filter(|var| match &exclude_variable_id {
					Some(id) => var.id != *id,
					None => true,
				})
				.any(|var| var.key == key.trim());
			Ok(Success::ok(key_exists))
		}
		Ok(None) => Err(Fail::new("404", String::from("没有找到配置"))),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn check_config_name_exists(
	config_name: String,
	exclude_config_id: Option<String>,
	state: State<'_, AppState>,
) -> SResult<bool> {
	let db_conn = state.db_conn.clone();
	let config = QueriesService::list_env_configs_by_name(
		&db_conn,
		exclude_config_id,
		config_name.trim().to_string(),
	)
	.await
	.map_err(|e| {
		log::error!("检查配置名是否存在失败: {:?}", e);
		Fail::with_message(String::from("未获取到配置信息"))
	})?;
	Ok(Success::ok(!config.is_empty()))
}

#[tauri::command]
pub async fn export_env_config<R: tauri::Runtime>(
	id: String,
	state: State<'_, AppState>,
	app: tauri::AppHandle<R>,
) -> SResult<()> {
	let db_conn = state.db_conn.clone();
	let config = QueriesService::get_env_config_with_groups(&db_conn, id)
		.await
		.map_err(|e| Fail::with_message(e.to_string()))?
		.ok_or_else(|| Fail::new("404", String::from("没有找到配置")))?;
	let config_json_str = serde_json::to_string_pretty(&config)
		.map_err(|e| Fail::with_message(format!("序列化配置失败: {e}")))?;
	let settings = Settings::load_from_store(&app)
		.map_err(|e| Fail::with_message(format!("获取应用配置失败: {e}")))?;
	let data_dir_string = settings.get_data_dir();
	let data_dir = Path::new(&data_dir_string);
	fs::create_dir_all(data_dir)
		.map_err(|e| Fail::with_message(format!("创建导出目录失败: {e}")))?;
	let date = chrono::Local::now().format("%Y%m%d%H%M%S%f");
	let safe_name = sanitize_file_name(&config.name);
	let config_file_path = data_dir.join(format!("导出-{safe_name}-{}-{date}.json", config.id));
	fs::write(&config_file_path, config_json_str.as_bytes())
		.map_err(|e| Fail::with_message(format!("写入导出文件失败: {e}")))?;

	let config_path_string = config_file_path.to_string_lossy().to_string();
	if let Err(e) = app.opener().reveal_item_in_dir(&config_path_string) {
		log::warn!("导出成功但打开目录失败: {e}");
	}
	Ok(Success::ok(()))
}

#[tauri::command]
pub async fn import_env_config_from_file(
	file_path: String,
	config_name: String,
	state: State<'_, AppState>,
) -> SResult<()> {
	let config_name = validate_name("配置名称", &config_name)?;
	let metadata =
		fs::metadata(&file_path).map_err(|e| Fail::with_message(format!("打开文件失败: {e}")))?;
	if metadata.len() > MAX_IMPORT_BYTES as u64 {
		return Err(Fail::with_message(String::from(
			"配置文件过大，最大支持 5MB",
		)));
	}
	let bytes =
		fs::read(&file_path).map_err(|e| Fail::with_message(format!("读取文件失败: {e}")))?;
	let mut config: EnvConfig = serde_json::from_slice(&bytes)
		.map_err(|e| Fail::with_message(format!("文件格式有误: {e}")))?;
	validate_config(&config)?;
	config.clean_ids();
	config.name = config_name;
	let db_conn = state.db_conn.clone();
	check_name_available(&db_conn, &config.name, None).await?;
	match TransactionService::create_env_config(&db_conn, EnvConfig::into(config)).await {
		Ok(_result) => Ok(Success::ok(())),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn import_env_config_from_url(
	url: String,
	config_name: String,
	state: State<'_, AppState>,
) -> SResult<()> {
	let config_name = validate_name("配置名称", &config_name)?;
	let parsed_url = reqwest::Url::parse(url.trim())
		.map_err(|e| Fail::with_message(format!("链接格式有误: {e}")))?;
	if !matches!(parsed_url.scheme(), "http" | "https") {
		return Err(Fail::with_message(String::from(
			"仅支持 http 或 https 链接",
		)));
	}
	let client = reqwest::Client::builder()
		.timeout(Duration::from_secs(15))
		.build()
		.map_err(|e| Fail::with_message(format!("创建网络请求失败: {e}")))?;
	let response = client
		.get(parsed_url)
		.send()
		.await
		.map_err(|e| Fail::with_message(format!("获取配置失败: {e}")))?;
	if !response.status().is_success() {
		return Err(Fail::with_message(format!(
			"获取配置失败: HTTP {}",
			response.status()
		)));
	}
	if let Some(length) = response.content_length()
		&& length > MAX_IMPORT_BYTES as u64
	{
		return Err(Fail::with_message(String::from(
			"远程配置文件过大，最大支持 5MB",
		)));
	}
	let bytes = response
		.bytes()
		.await
		.map_err(|e| Fail::with_message(format!("读取远程配置失败: {e}")))?;
	if bytes.len() > MAX_IMPORT_BYTES {
		return Err(Fail::with_message(String::from(
			"远程配置文件过大，最大支持 5MB",
		)));
	}
	let mut config: EnvConfig = serde_json::from_slice(&bytes)
		.map_err(|e| Fail::with_message(format!("内容格式有误: {e}")))?;
	validate_config(&config)?;
	config.clean_ids();
	config.name = config_name;
	let db_conn = state.db_conn.clone();
	check_name_available(&db_conn, &config.name, None).await?;
	match TransactionService::create_env_config(&db_conn, EnvConfig::into(config)).await {
		Ok(_result) => Ok(Success::ok(())),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn apply_env_config(id: Option<String>, state: State<'_, AppState>) -> SResult<()> {
	if !platform_capabilities().supports_apply {
		return Err(Fail::with_message(String::from(
			"当前平台不支持修改系统环境变量",
		)));
	}
	let db_conn = state.db_conn.clone();
	match id {
		Some(id) => {
			let config = QueriesService::get_env_config_with_groups(&db_conn, id)
				.await
				.map_err(|e| {
					log::error!("应用配置失败: 获取配置失败 {:?}", e);
					Fail::with_message(String::from("获取配置失败"))
				})?
				.ok_or_else(|| Fail::with_message(String::from("没有找到配置")))?;
			if !config.is_active {
				return Err(Fail::with_message(String::from("配置未激活")));
			}
			apply_config_variables(&config)?;
			Ok(Success::ok(()))
		}
		None => {
			let configs = QueriesService::list_env_configs_with_group_active(&db_conn)
				.await
				.map_err(|e| {
					log::error!("应用配置失败: 获取激活配置失败 {:?}", e);
					Fail::with_message(String::from("获取激活配置失败"))
				})?;
			if configs.is_empty() {
				return Err(Fail::with_message(String::from("没有激活的配置")));
			}
			let mut user_entries = Vec::new();
			let mut system_entries = Vec::new();
			for config in configs {
				let (var_type, entries) = config_scope_and_entries(&config)?;
				match var_type {
					EnvironmentVarsType::USER => user_entries.extend(entries),
					EnvironmentVarsType::SYSTEM => system_entries.extend(entries),
				}
			}
			for (var_type, entries) in [
				(EnvironmentVarsType::USER, user_entries),
				(EnvironmentVarsType::SYSTEM, system_entries),
			] {
				if entries.is_empty() {
					continue;
				}
				let manager = get_environment_vars_manager(&var_type);
				manager.inner().set_many(&entries).map_err(|e| {
					Fail::with_message(format!(
						"应用激活配置到 {} 环境变量失败: {e}",
						var_type.as_str()
					))
				})?;
			}
			Ok(Success::ok(()))
		}
	}
}
