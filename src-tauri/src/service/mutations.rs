// 负责“写”操作（增、改、删），即对数据库的数据进行变更。这里会用到 ActiveModel，通常是业务层的写接口。
use sea_orm::*;

use crate::entity::{env_config, variable_group};

pub struct MutationsService;

impl MutationsService {
	pub async fn create_env_config(
		db: &DbConn,
		env_config: env_config::ActiveModel,
	) -> Result<String, DbErr> {
		Ok(env_config.insert(db).await?.id)
	}

	pub async fn update_env_config(
		db: &DbConn,
		env_config: env_config::ActiveModel,
	) -> Result<(), DbErr> {
		let id = env_config.clone().id.unwrap();
		env_config::Entity::find_by_id(id.clone())
			.one(db)
			.await?
			.ok_or(DbErr::RecordNotFound(format!("没有找到 {id} 环境变量配置")))?;
		env_config.update(db).await?;
		Ok(())
	}

	pub async fn delete_env_config(db: &DbConn, id: String) -> Result<(), DbErr> {
		let model = env_config::Entity::find_by_id(id.clone())
			.one(db)
			.await?
			.ok_or(DbErr::RecordNotFound(format!("没有找到 {id} 环境变量配置")))?;
		model.into_active_model().delete(db).await?;
		Ok(())
	}

	pub async fn create_variable_group(
		db: &DbConn,
		model: variable_group::ActiveModel,
	) -> Result<String, DbErr> {
		Ok(model.insert(db).await?.id)
	}

	pub async fn update_variable_group(
		db: &DbConn,
		model: variable_group::ActiveModel,
	) -> Result<(), DbErr> {
		let id = model.clone().id.unwrap();
		variable_group::Entity::find_by_id(id.clone())
			.one(db)
			.await?
			.ok_or(DbErr::RecordNotFound(format!("没有找到 {id} 分组")))?;
		model.update(db).await?;
		Ok(())
	}
}
