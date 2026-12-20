use super::*;
use crate::AppState;
use crate::model::EnvironmentVariable;
use crate::service::{QueriesService, TransactionService};
use sea_orm::DatabaseConnection;
use tauri::State;

async fn ensure_unique_key(
	db: &DatabaseConnection,
	group_id: &str,
	exclude_variable_id: Option<&str>,
	key: &str,
) -> Result<(), Fail> {
	let group = QueriesService::get_variable_group(db, group_id.to_string())
		.await
		.map_err(|e| Fail::with_message(e.to_string()))?
		.ok_or_else(|| Fail::new("404", String::from("没有找到分组")))?;
	let config = QueriesService::get_env_config_with_groups(db, group.config_id)
		.await
		.map_err(|e| Fail::with_message(e.to_string()))?
		.ok_or_else(|| Fail::new("404", String::from("没有找到配置")))?;
	let duplicate = config
		.groups
		.iter()
		.flatten()
		.flat_map(|group| group.variables.iter().flatten())
		.filter(|variable| {
			exclude_variable_id
				.map(|id| variable.id != id)
				.unwrap_or(true)
		})
		.any(|variable| variable.key == key);
	if duplicate {
		return Err(Fail::with_message(format!("配置中已存在环境变量 {key}")));
	}
	Ok(())
}

#[tauri::command]
pub async fn list_environment_variables(
	group_id: String,
	state: State<'_, AppState>,
) -> SResult<Vec<EnvironmentVariable>> {
	let db_conn = state.db_conn.clone();
	match QueriesService::list_environment_variables(&db_conn, group_id).await {
		Ok(models) => {
			let mut variables: Vec<EnvironmentVariable> =
				models.into_iter().map(EnvironmentVariable::from).collect();
			variables.sort_by_key(|item| item.key.to_lowercase());
			Ok(Success::ok(variables))
		}
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn get_environment_variable(
	id: String,
	state: State<'_, AppState>,
) -> SResult<EnvironmentVariable> {
	let db_conn = state.db_conn.clone();
	match QueriesService::get_environment_variable(&db_conn, id).await {
		Ok(Some(model)) => Ok(Success::ok(EnvironmentVariable::from(model))),
		Ok(None) => Err(Fail::new("404", String::from("没有找到环境变量"))),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn create_environment_variable(
	group_id: String,
	mut variable: EnvironmentVariable,
	state: State<'_, AppState>,
) -> SResult<String> {
	variable.key = validate_env_key(&variable.key)?;
	let db_conn = state.db_conn.clone();
	ensure_unique_key(&db_conn, &group_id, None, &variable.key).await?;
	match TransactionService::create_environment_variable(&db_conn, group_id, variable).await {
		Ok(variable_id) => Ok(Success::ok(variable_id)),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn update_environment_variable(
	group_id: String,
	mut variable: EnvironmentVariable,
	state: State<'_, AppState>,
) -> SResult<()> {
	if variable.id.trim().is_empty() {
		return Err(Fail::with_message(String::from("缺失环境变量标识")));
	}
	variable.key = validate_env_key(&variable.key)?;
	let db_conn = state.db_conn.clone();
	ensure_unique_key(&db_conn, &group_id, Some(&variable.id), &variable.key).await?;
	match TransactionService::update_environment_variable(&db_conn, group_id, variable).await {
		Ok(_) => Ok(Success::ok(())),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn delete_environment_variable(
	group_id: String,
	id: String,
	state: State<'_, AppState>,
) -> SResult<()> {
	let db_conn = state.db_conn.clone();
	match TransactionService::delete_environment_variable(&db_conn, group_id, id).await {
		Ok(_) => Ok(Success::ok(())),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}
