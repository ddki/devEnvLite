use serde::{Deserialize, Serialize};

use crate::model::EnvironmentVariable;

#[derive(Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct VariableGroup {
	pub id: String,
	#[serde(rename = "configId")]
	pub config_id: String,
	pub name: String,
	pub description: Option<String>,
	pub sort: Option<i32>,
	pub variables: Option<Vec<EnvironmentVariable>>,
}

impl From<crate::entity::variable_group::Model> for VariableGroup {
	fn from(model: crate::entity::variable_group::Model) -> Self {
		VariableGroup {
			id: model.id,
			config_id: model.config_id,
			name: model.name,
			description: model.description,
			sort: model.sort,
			variables: Some(vec![]),
		}
	}
}

impl From<VariableGroup> for crate::entity::variable_group::ActiveModel {
	fn from(value: VariableGroup) -> Self {
		let id = if value.id.is_empty() {
			ulid::Ulid::generate().to_string()
		} else {
			value.id
		};
		crate::entity::variable_group::ActiveModel {
			id: sea_orm::ActiveValue::Set(id),
			config_id: sea_orm::ActiveValue::Set(value.config_id),
			name: sea_orm::ActiveValue::Set(value.name),
			description: sea_orm::ActiveValue::Set(value.description),
			sort: sea_orm::ActiveValue::Set(value.sort),
		}
	}
}

impl VariableGroup {
	pub fn clean_ids(&mut self) {
		self.id = ulid::Ulid::generate().to_string();
		if let Some(variable) = &mut self.variables {
			for variable in variable {
				variable.clean_ids();
			}
		}
	}
}
