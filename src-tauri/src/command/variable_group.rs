use super::*;
use crate::AppState;
use crate::model::VariableGroup;
use crate::service::{MutationsService, QueriesService, TransactionService};
use sea_orm::DatabaseConnection;
use tauri::State;

async fn ensure_unique_group_name(
	db: &DatabaseConnection,
	config_id: &str,
	exclude_group_id: Option<&str>,
	name: &str,
) -> Result<(), Fail> {
	let config = QueriesService::get_env_config(db, config_id.to_string())
		.await
		.map_err(|e| Fail::with_message(e.to_string()))?
		.ok_or_else(|| Fail::new("404", String::from("没有找到配置")))?;
	let groups = QueriesService::list_variable_groups(db, config.id)
		.await
		.map_err(|e| Fail::with_message(e.to_string()))?;
	let duplicate = groups
		.iter()
		.filter(|group| exclude_group_id.map(|id| group.id != id).unwrap_or(true))
		.any(|group| group.name == name);
	if duplicate {
		return Err(Fail::with_message(format!("分组名称 {name} 已存在")));
	}
	Ok(())
}

#[tauri::command]
pub async fn list_variable_groups(
	config_id: String,
	state: State<'_, AppState>,
) -> SResult<Vec<VariableGroup>> {
	let db_conn = state.db_conn.clone();
	match QueriesService::list_variable_groups(&db_conn, config_id).await {
		Ok(models) => {
			let groups = models.into_iter().map(VariableGroup::from).collect();
			Ok(Success::ok(groups))
		}
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn list_variable_groups_with_variables(
	config_id: String,
	state: State<'_, AppState>,
) -> SResult<Vec<VariableGroup>> {
	let db_conn = state.db_conn.clone();
	match QueriesService::list_variable_groups_with_variables(&db_conn, config_id).await {
		Ok(groups) => Ok(Success::ok(groups)),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn get_variable_group(id: String, state: State<'_, AppState>) -> SResult<VariableGroup> {
	let db_conn = state.db_conn.clone();
	match QueriesService::get_variable_group(&db_conn, id).await {
		Ok(Some(group)) => Ok(Success::ok(VariableGroup::from(group))),
		Ok(None) => Err(Fail::new("404", String::from("没有找到环境变量分组"))),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn get_variable_group_with_variables(
	id: String,
	state: State<'_, AppState>,
) -> SResult<VariableGroup> {
	let db_conn = state.db_conn.clone();
	match QueriesService::get_variable_group_with_variables(&db_conn, id).await {
		Ok(Some(group)) => Ok(Success::ok(group)),
		Ok(None) => Err(Fail::new("404", String::from("没有找到环境变量分组"))),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn create_variable_group(
	mut group: VariableGroup,
	state: State<'_, AppState>,
) -> SResult<String> {
	group.name = validate_name("分组名称", &group.name)?;
	let db_conn = state.db_conn.clone();
	ensure_unique_group_name(&db_conn, &group.config_id, None, &group.name).await?;
	group.id = String::default();
	match MutationsService::create_variable_group(&db_conn, VariableGroup::into(group)).await {
		Ok(result) => Ok(Success::ok(result)),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn update_variable_group(
	mut group: VariableGroup,
	state: State<'_, AppState>,
) -> SResult<()> {
	if group.id.trim().is_empty() {
		return Err(Fail::with_message(String::from("缺失分组标识")));
	}
	group.name = validate_name("分组名称", &group.name)?;
	let db_conn = state.db_conn.clone();
	ensure_unique_group_name(&db_conn, &group.config_id, Some(&group.id), &group.name).await?;
	match MutationsService::update_variable_group(&db_conn, VariableGroup::into(group)).await {
		Ok(_) => Ok(Success::ok(())),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}

#[tauri::command]
pub async fn delete_variable_group(id: String, state: State<'_, AppState>) -> SResult<()> {
	let db_conn = state.db_conn.clone();
	match TransactionService::delete_variable_group(&db_conn, id).await {
		Ok(_) => Ok(Success::ok(())),
		Err(e) => Err(Fail::with_message(e.to_string())),
	}
}
