use serde::{Deserialize, Serialize};

pub mod env_config;
pub mod environment_variable;
pub mod os_environment_variable;
pub mod platform;
pub mod settings;
pub mod variable_group;

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Success<T> {
	pub code: Option<String>,
	pub message: Option<String>,
	pub data: Option<T>,
}

impl<T> Success<T> {
	pub fn ok(data: T) -> Self {
		Success {
			code: Some("200".to_string()),
			message: Some("成功".to_string()),
			data: Some(data),
		}
	}
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Fail {
	pub code: Option<String>,
	pub message: Option<String>,
}

impl Fail {
	pub fn new(code: &str, message: String) -> Self {
		Fail {
			code: Some(code.to_string()),
			message: Some(message),
		}
	}

	pub fn with_message(message: String) -> Self {
		Fail {
			code: Some("500".to_string()),
			message: Some(message),
		}
	}
}

pub type SResult<T> = Result<Success<T>, Fail>;

pub fn validate_name(field: &str, value: &str) -> Result<String, Fail> {
	let trimmed = value.trim();
	if trimmed.is_empty() {
		return Err(Fail::with_message(format!("{field}不能为空")));
	}
	if trimmed.chars().count() > 120 {
		return Err(Fail::with_message(format!(
			"{field}长度不能超过 120 个字符"
		)));
	}
	if trimmed.contains(['/', '\\', '\0']) {
		return Err(Fail::with_message(format!("{field}不能包含路径分隔符")));
	}
	Ok(trimmed.to_string())
}

pub fn validate_env_key(key: &str) -> Result<String, Fail> {
	let trimmed = key.trim();
	if trimmed.is_empty() {
		return Err(Fail::with_message(String::from("环境变量键不能为空")));
	}
	if trimmed.contains('=') || trimmed.contains('\0') {
		return Err(Fail::with_message(String::from(
			"环境变量键不能包含 = 或空字符",
		)));
	}
	Ok(trimmed.to_string())
}
