use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct EnvironmentVariable {
	pub id: String,
	pub key: String,
	pub value: String,
	pub description: Option<String>,
	pub sort: Option<i32>,
}

impl From<crate::entity::environment_variable::Model> for EnvironmentVariable {
	fn from(model: crate::entity::environment_variable::Model) -> Self {
		EnvironmentVariable {
			id: model.id,
			key: model.key,
			value: model.value,
			description: model.description,
			// 这里先给默认值，调用from之后，手动设置sort
			sort: Some(1),
		}
	}
}

impl From<EnvironmentVariable> for crate::entity::environment_variable::ActiveModel {
	fn from(value: EnvironmentVariable) -> Self {
		let id = if value.id.is_empty() {
			ulid::Ulid::generate().to_string()
		} else {
			value.id
		};
		crate::entity::environment_variable::ActiveModel {
			id: sea_orm::ActiveValue::Set(id),
			key: sea_orm::ActiveValue::Set(value.key),
			value: sea_orm::ActiveValue::Set(value.value),
			description: sea_orm::ActiveValue::Set(value.description),
		}
	}
}

impl EnvironmentVariable {
	pub fn clean_ids(&mut self) {
		self.id = ulid::Ulid::generate().to_string();
	}
}
