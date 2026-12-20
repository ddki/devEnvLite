use sea_orm::*;

use crate::{
	entity::{env_config, environment_variable, variable_group, variable_group_mapping},
	model::{EnvConfig, EnvironmentVariable},
	service::QueriesService,
};

// 负责复杂的事务操作，比如多表联合写入、批量操作等。用于保证数据一致性和原子性
pub struct TransactionService;

impl TransactionService {
	pub async fn create_env_config(
		db: &DbConn,
		config: EnvConfig,
	) -> Result<String, TransactionError<DbErr>> {
		db.transaction::<_, String, DbErr>(|txn| {
			Box::pin(async move {
				let config_id = ulid::Ulid::generate().to_string();
				env_config::ActiveModel {
					id: Set(config_id.clone()),
					name: Set(config.name),
					scope: Set(config.scope),
					description: Set(config.description),
					is_active: Set(config.is_active),
					sort: Set(config.sort),
				}
				.insert(txn)
				.await?;

				for group_item in config.groups.unwrap_or_default() {
					let group_id = ulid::Ulid::generate().to_string();
					let group = variable_group::ActiveModel {
						id: Set(group_id.clone()),
						config_id: Set(config_id.clone()),
						name: Set(group_item.name),
						description: Set(group_item.description),
						sort: Set(group_item.sort),
					};
					variable_group::Entity::insert(group).exec(txn).await?;

					let mut variables = Vec::<environment_variable::ActiveModel>::new();
					let mut variable_group_mapping =
						Vec::<variable_group_mapping::ActiveModel>::new();

					for variable_item in group_item.variables.unwrap_or_default() {
						let variable_id = ulid::Ulid::generate().to_string();
						variables.push(environment_variable::ActiveModel {
							id: Set(variable_id.clone()),
							key: Set(variable_item.key),
							value: Set(variable_item.value),
							description: Set(variable_item.description),
						});
						variable_group_mapping.push(variable_group_mapping::ActiveModel {
							variable_id: Set(variable_id),
							group_id: Set(group_id.clone()),
							sort: Set(variable_item.sort),
						});
					}
					if !variables.is_empty() {
						environment_variable::Entity::insert_many(variables)
							.exec(txn)
							.await?;
					}
					if !variable_group_mapping.is_empty() {
						variable_group_mapping::Entity::insert_many(variable_group_mapping)
							.exec(txn)
							.await?;
					}
				}
				Ok(config_id)
			})
		})
		.await
	}

	pub async fn delete_env_config(db: &DbConn, id: String) -> Result<(), TransactionError<DbErr>> {
		db.transaction::<_, (), DbErr>(|txn| {
			Box::pin(async move {
				let config = env_config::Entity::find_by_id(id.clone())
					.one(txn)
					.await?
					.ok_or_else(|| DbErr::RecordNotFound(format!("没有找到 {id} 环境变量配置")))?;

				let groups = variable_group::Entity::find()
					.filter(variable_group::Column::ConfigId.eq(config.id.clone()))
					.all(txn)
					.await?;
				let group_ids: Vec<String> = groups.iter().map(|group| group.id.clone()).collect();

				let mappings = if group_ids.is_empty() {
					Vec::new()
				} else {
					variable_group_mapping::Entity::find()
						.filter(variable_group_mapping::Column::GroupId.is_in(group_ids.clone()))
						.all(txn)
						.await?
				};

				if !group_ids.is_empty() {
					variable_group_mapping::Entity::delete_many()
						.filter(variable_group_mapping::Column::GroupId.is_in(group_ids.clone()))
						.exec(txn)
						.await?;
					variable_group::Entity::delete_many()
						.filter(variable_group::Column::Id.is_in(group_ids))
						.exec(txn)
						.await?;
				}

				let variable_ids: Vec<String> = mappings
					.into_iter()
					.map(|mapping| mapping.variable_id)
					.collect();
				if !variable_ids.is_empty() {
					environment_variable::Entity::delete_many()
						.filter(environment_variable::Column::Id.is_in(variable_ids))
						.exec(txn)
						.await?;
				}

				env_config::Entity::delete_by_id(config.id)
					.exec(txn)
					.await?;
				Ok(())
			})
		})
		.await
	}

	pub async fn delete_variable_group(
		db: &DbConn,
		id: String,
	) -> Result<(), TransactionError<DbErr>> {
		db.transaction::<_, (), DbErr>(|txn| {
			Box::pin(async move {
				let group = variable_group::Entity::find_by_id(id.clone())
					.one(txn)
					.await?
					.ok_or_else(|| DbErr::RecordNotFound(format!("没有找到 {id} 分组")))?;

				let mappings = variable_group_mapping::Entity::find()
					.filter(variable_group_mapping::Column::GroupId.eq(group.id.clone()))
					.all(txn)
					.await?;
				variable_group_mapping::Entity::delete_many()
					.filter(variable_group_mapping::Column::GroupId.eq(group.id.clone()))
					.exec(txn)
					.await?;

				let variable_ids: Vec<String> = mappings
					.into_iter()
					.map(|mapping| mapping.variable_id)
					.collect();
				if !variable_ids.is_empty() {
					environment_variable::Entity::delete_many()
						.filter(environment_variable::Column::Id.is_in(variable_ids))
						.exec(txn)
						.await?;
				}

				variable_group::Entity::delete_by_id(group.id)
					.exec(txn)
					.await?;
				Ok(())
			})
		})
		.await
	}

	pub async fn create_environment_variable(
		db: &DbConn,
		group_id: String,
		variable: EnvironmentVariable,
	) -> Result<String, TransactionError<DbErr>> {
		let group = QueriesService::get_variable_group(db, group_id.clone())
			.await
			.map_err(TransactionError::Transaction)?
			.ok_or_else(|| {
				TransactionError::Transaction(DbErr::RecordNotFound(format!(
					"没有找到 {group_id} 分组"
				)))
			})?;
		db.transaction::<_, String, DbErr>(|txn| {
			Box::pin(async move {
				let variable_id = ulid::Ulid::generate().to_string();
				environment_variable::ActiveModel {
					id: Set(variable_id.clone()),
					key: Set(variable.key),
					value: Set(variable.value),
					description: Set(variable.description),
				}
				.insert(txn)
				.await?;
				variable_group_mapping::ActiveModel {
					variable_id: Set(variable_id.clone()),
					group_id: Set(group.id),
					sort: Set(variable.sort),
				}
				.insert(txn)
				.await?;
				Ok(variable_id)
			})
		})
		.await
	}

	pub async fn update_environment_variable(
		db: &DbConn,
		group_id: String,
		variable: EnvironmentVariable,
	) -> Result<String, TransactionError<DbErr>> {
		db.transaction::<_, String, DbErr>(|txn| {
			let variable_id = variable.id.clone();
			Box::pin(async move {
				environment_variable::Entity::find_by_id(variable_id.clone())
					.one(txn)
					.await?
					.ok_or_else(|| {
						DbErr::RecordNotFound(format!("没有找到 {variable_id} 环境变量"))
					})?;
				variable_group_mapping::Entity::find()
					.filter(variable_group_mapping::Column::VariableId.eq(variable_id.clone()))
					.filter(variable_group_mapping::Column::GroupId.eq(group_id.clone()))
					.one(txn)
					.await?
					.ok_or_else(|| {
						DbErr::RecordNotFound(format!(
							"没有找到分组成员 {} / {}",
							group_id, variable_id
						))
					})?;

				environment_variable::ActiveModel {
					id: Set(variable_id.clone()),
					key: Set(variable.key),
					value: Set(variable.value),
					description: Set(variable.description),
				}
				.update(txn)
				.await?;

				variable_group_mapping::ActiveModel {
					variable_id: Set(variable_id.clone()),
					group_id: Set(group_id),
					sort: Set(variable.sort),
				}
				.update(txn)
				.await?;
				Ok(variable_id)
			})
		})
		.await
	}

	pub async fn delete_environment_variable(
		db: &DbConn,
		group_id: String,
		variable_id: String,
	) -> Result<(), TransactionError<DbErr>> {
		db.transaction::<_, (), DbErr>(|txn| {
			Box::pin(async move {
				let mapping = variable_group_mapping::Entity::find()
					.filter(variable_group_mapping::Column::VariableId.eq(variable_id.clone()))
					.filter(variable_group_mapping::Column::GroupId.eq(group_id.clone()))
					.one(txn)
					.await?
					.ok_or_else(|| {
						DbErr::RecordNotFound(format!(
							"没有找到分组成员 {} / {}",
							group_id, variable_id
						))
					})?;
				variable_group_mapping::Entity::delete_by_id((
					mapping.group_id,
					mapping.variable_id.clone(),
				))
				.exec(txn)
				.await?;
				environment_variable::Entity::delete_by_id(variable_id)
					.exec(txn)
					.await?;
				Ok(())
			})
		})
		.await
	}
}
