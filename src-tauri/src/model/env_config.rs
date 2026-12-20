use sea_orm::ActiveValue::Set;
use serde::{Deserialize, Serialize};

use crate::{
	entity::env_config,
	model::{EnvironmentVariable, VariableGroup},
};

#[derive(Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct EnvConfig {
	pub id: String,
	pub name: String,
	pub scope: String,
	pub description: Option<String>,
	#[serde(rename = "isActive")]
	pub is_active: bool,
	pub sort: Option<i32>,
	pub groups: Option<Vec<VariableGroup>>,
}

impl From<env_config::Model> for EnvConfig {
	fn from(model: env_config::Model) -> Self {
		EnvConfig {
			id: model.id,
			name: model.name,
			scope: model.scope,
			description: model.description,
			is_active: model.is_active,
			sort: model.sort,
			groups: Some(vec![]),
		}
	}
}

impl From<EnvConfig> for env_config::ActiveModel {
	fn from(value: EnvConfig) -> Self {
		let id = if value.id.is_empty() {
			ulid::Ulid::generate().to_string()
		} else {
			value.id
		};
		env_config::ActiveModel {
			id: Set(id),
			name: Set(value.name),
			scope: Set(value.scope),
			description: Set(value.description),
			is_active: Set(value.is_active),
			sort: Set(value.sort),
		}
	}
}

impl EnvConfig {
	pub fn clean_ids(&mut self) {
		self.id = ulid::Ulid::generate().to_string();
		if let Some(groups) = &mut self.groups {
			for group in groups {
				group.clean_ids();
			}
		}
	}

	pub fn flatten_variables(&self) -> Vec<EnvironmentVariable> {
		if let Some(groups) = &self.groups {
			groups
				.iter()
				.flat_map(|group| group.variables.iter().flatten())
				.cloned()
				.collect()
		} else {
			vec![]
		}
	}
}
