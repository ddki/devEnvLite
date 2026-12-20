use app_lib::db::{connect_database, database_url};
use app_lib::model::{EnvConfig, EnvironmentVariable, VariableGroup};
use app_lib::service::{MutationsService, QueriesService, TransactionService};
use sea_orm::{DatabaseConnection, DbErr, TransactionError};
use tempfile::TempDir;

fn sample_config(name: &str) -> EnvConfig {
	let variables = vec![
		EnvironmentVariable {
			id: String::new(),
			key: "ZED".to_string(),
			value: "last".to_string(),
			description: None,
			sort: Some(2),
		},
		EnvironmentVariable {
			id: String::new(),
			key: "ALPHA".to_string(),
			value: "first".to_string(),
			description: Some("first variable".to_string()),
			sort: Some(1),
		},
	];
	let groups = vec![
		VariableGroup {
			id: String::new(),
			config_id: String::new(),
			name: "Second".to_string(),
			description: None,
			sort: Some(2),
			variables: Some(variables.clone()),
		},
		VariableGroup {
			id: String::new(),
			config_id: String::new(),
			name: "First".to_string(),
			description: None,
			sort: Some(1),
			variables: Some(variables),
		},
	];
	EnvConfig {
		id: String::new(),
		name: name.to_string(),
		scope: "user".to_string(),
		description: Some("Sample config".to_string()),
		is_active: true,
		sort: Some(1),
		groups: Some(groups),
	}
}

async fn test_db() -> (TempDir, DatabaseConnection) {
	let dir = tempfile::tempdir().expect("create temp dir");
	let url = database_url(dir.path().to_str().expect("temp path is utf-8"));
	let db = connect_database(&url).await.expect("connect database");
	(dir, db)
}

#[tokio::test]
async fn creates_and_reads_config_with_sorted_groups_and_variables() {
	let (_dir, db) = test_db().await;
	let config_id = TransactionService::create_env_config(&db, sample_config("Sample"))
		.await
		.expect("create config");
	let stored = QueriesService::get_env_config_with_groups(&db, config_id.clone())
		.await
		.expect("query config")
		.expect("config exists");
	assert_eq!(stored.name, "Sample");
	assert!(stored.is_active);
	assert_eq!(
		stored
			.groups
			.as_ref()
			.unwrap()
			.iter()
			.map(|group| group.name.as_str())
			.collect::<Vec<_>>(),
		vec!["First", "Second"]
	);
	let variables = stored.groups.as_ref().unwrap()[0]
		.variables
		.as_ref()
		.unwrap();
	assert_eq!(
		variables.iter().map(|v| v.key.as_str()).collect::<Vec<_>>(),
		vec!["ALPHA", "ZED"]
	);
	assert_eq!(variables[0].sort, Some(1));
}

#[tokio::test]
async fn updates_and_deletes_environment_variable() {
	let (_dir, db) = test_db().await;
	let config_id = TransactionService::create_env_config(&db, sample_config("Vars"))
		.await
		.expect("create config");
	let stored = QueriesService::get_env_config_with_groups(&db, config_id)
		.await
		.unwrap()
		.unwrap();
	let group = &stored.groups.as_ref().unwrap()[0];
	let variable = &group.variables.as_ref().unwrap()[0];

	TransactionService::update_environment_variable(
		&db,
		group.id.clone(),
		EnvironmentVariable {
			id: variable.id.clone(),
			key: variable.key.clone(),
			value: "changed".to_string(),
			description: Some("updated".to_string()),
			sort: Some(9),
		},
	)
	.await
	.expect("update variable");
	let updated = QueriesService::get_environment_variable(&db, variable.id.clone())
		.await
		.unwrap()
		.unwrap();
	assert_eq!(updated.value, "changed");

	let missing = TransactionService::delete_environment_variable(
		&db,
		group.id.clone(),
		"missing-id".to_string(),
	)
	.await;
	assert!(matches!(
		missing,
		Err(TransactionError::Transaction(DbErr::RecordNotFound(_)))
	));

	TransactionService::delete_environment_variable(&db, group.id.clone(), variable.id.clone())
		.await
		.expect("delete variable");
	assert!(
		QueriesService::get_environment_variable(&db, variable.id.clone())
			.await
			.unwrap()
			.is_none()
	);
}

#[tokio::test]
async fn deleting_group_cascades_mappings_and_variables() {
	let (_dir, db) = test_db().await;
	let config_id = TransactionService::create_env_config(&db, sample_config("GroupDelete"))
		.await
		.expect("create config");
	let stored = QueriesService::get_env_config_with_groups(&db, config_id.clone())
		.await
		.unwrap()
		.unwrap();
	let group = stored.groups.as_ref().unwrap()[0].clone();
	let variable_ids: Vec<String> = group
		.variables
		.as_ref()
		.unwrap()
		.iter()
		.map(|v| v.id.clone())
		.collect();

	TransactionService::delete_variable_group(&db, group.id.clone())
		.await
		.expect("delete group");
	let after = QueriesService::get_env_config_with_groups(&db, config_id)
		.await
		.unwrap()
		.unwrap();
	assert_eq!(after.groups.as_ref().unwrap().len(), 1);
	for id in variable_ids {
		assert!(
			QueriesService::get_environment_variable(&db, id)
				.await
				.unwrap()
				.is_none()
		);
	}
}

#[tokio::test]
async fn deleting_config_cascades_groups_and_variables() {
	let (_dir, db) = test_db().await;
	let config_id = TransactionService::create_env_config(&db, sample_config("ConfigDelete"))
		.await
		.expect("create config");
	let stored = QueriesService::get_env_config_with_groups(&db, config_id.clone())
		.await
		.unwrap()
		.unwrap();
	let group_ids: Vec<String> = stored
		.groups
		.as_ref()
		.unwrap()
		.iter()
		.map(|group| group.id.clone())
		.collect();

	TransactionService::delete_env_config(&db, config_id.clone())
		.await
		.expect("delete config");
	assert!(
		QueriesService::get_env_config(&db, config_id)
			.await
			.unwrap()
			.is_none()
	);
	for group_id in group_ids {
		assert!(
			QueriesService::get_variable_group(&db, group_id)
				.await
				.unwrap()
				.is_none()
		);
	}
}

#[tokio::test]
async fn rejects_deleting_missing_config() {
	let (_dir, db) = test_db().await;
	let result = TransactionService::delete_env_config(&db, "missing".to_string()).await;
	assert!(matches!(
		result,
		Err(TransactionError::Transaction(DbErr::RecordNotFound(_)))
	));
}

#[tokio::test]
async fn supports_simple_config_crud() {
	let (_dir, db) = test_db().await;
	let created = MutationsService::create_env_config(&db, sample_config("Simple").into())
		.await
		.expect("create simple config");
	let mut config = EnvConfig::from(
		QueriesService::get_env_config(&db, created.clone())
			.await
			.unwrap()
			.unwrap(),
	);
	config.name = "Renamed".to_string();
	config.is_active = false;
	MutationsService::update_env_config(&db, config.into())
		.await
		.expect("update simple config");
	let updated = QueriesService::get_env_config(&db, created.clone())
		.await
		.unwrap()
		.unwrap();
	assert_eq!(updated.name, "Renamed");
	assert!(!updated.is_active);
	MutationsService::delete_env_config(&db, created.clone())
		.await
		.expect("delete simple config");
	assert!(
		QueriesService::get_env_config(&db, created)
			.await
			.unwrap()
			.is_none()
	);
}
