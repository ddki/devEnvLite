#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod macos_helpers;
pub mod posix;
#[cfg(target_os = "windows")]
pub mod windows;

use anyhow::Result;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

pub trait EnvironmentVars {
	fn read_envs(&self) -> Result<HashMap<String, String>>;
	fn get_keys(&self) -> Result<HashSet<String>>;
	fn get_value(&self, key: &str) -> Result<String>;
	fn set(&self, key: &str, value: &str) -> Result<()>;
	fn set_many(&self, entries: &[(String, String)]) -> Result<()> {
		for (key, value) in entries {
			self.set(key, value)?;
		}
		Ok(())
	}
	fn remove_key(&self, key: &str) -> Result<()>;
	fn remove_keys(&self, keys: Vec<String>) -> Result<()>;
	fn collate(&self, keys: Vec<String>) -> Result<()>;
	fn sort_value(&self, value: &str) -> Result<String>;
}

#[cfg(target_os = "windows")]
type EnvironmentVarsImpl = windows::WindowEnvironmentVars;

#[cfg(target_os = "linux")]
type EnvironmentVarsImpl = linux::LinuxEnvironmentVars;

#[cfg(target_os = "macos")]
type EnvironmentVarsImpl = macos::MacosEnvironmentVars;

pub fn sort_delimited_value(value: &str, separator: char) -> String {
	let separator = separator.to_string();
	let mut values: Vec<&str> = value
		.split(separator.as_str())
		.filter(|entry| !entry.is_empty())
		.collect();
	values.sort_by_key(|value| value.to_uppercase());
	values.join(&separator)
}

pub fn get_environment_vars_manager(
	env_type: &EnvironmentVarsType,
) -> EnvironmentVarsManager<EnvironmentVarsImpl> {
	EnvironmentVarsManager::new(EnvironmentVarsImpl {
		env_type: env_type.clone(),
	})
}

/// 环境变量管理
/// 环境变量的增删改查
pub struct EnvironmentVarsManager<T> {
	inner: T,
}

impl<T> EnvironmentVarsManager<T> {
	pub fn new(inner: T) -> Self {
		EnvironmentVarsManager { inner }
	}
	pub fn inner(&self) -> &T {
		&self.inner
	}
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnvironmentVarsType {
	USER,
	SYSTEM,
}

impl EnvironmentVarsType {
	// 为枚举变体提供对应的字符串表示
	pub fn as_str(&self) -> &'static str {
		match self {
			EnvironmentVarsType::USER => "user",
			EnvironmentVarsType::SYSTEM => "system",
		}
	}

	// 根据字符串返回对应的枚举变体
	#[allow(clippy::should_implement_trait)]
	pub fn from_str(value: &str) -> Result<Self, &'static str> {
		match value {
			"user" => Ok(EnvironmentVarsType::USER),
			"system" => Ok(EnvironmentVarsType::SYSTEM),
			_ => Err("Invalid environment variable type"),
		}
	}
}

impl std::fmt::Display for EnvironmentVarsType {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			EnvironmentVarsType::SYSTEM => write!(f, "system"),
			EnvironmentVarsType::USER => write!(f, "user"),
		}
	}
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformCapabilities {
	pub os: String,
	pub arch: String,
	pub supports_env_read: bool,
	pub supports_env_write: bool,
	pub supports_collate: bool,
	pub supports_backup: bool,
	pub supports_recover: bool,
	pub supports_apply: bool,
	pub supports_auto_update: bool,
	pub note: Option<String>,
}

pub fn platform_capabilities() -> PlatformCapabilities {
	let supported = cfg!(any(
		target_os = "windows",
		target_os = "linux",
		target_os = "macos"
	));
	let note = match std::env::consts::OS {
		"macos" => Some(String::from(
			"macOS 用户环境变量写入 ~/.config/devenvlite/env 并同步 shell 与 launchd；修改系统环境变量会请求管理员权限",
		)),
		"linux" => Some(String::from(
			"系统级环境变量写入 /etc/environment 可能需要管理员权限；Linux 自动更新仅支持 AppImage",
		)),
		_ => None,
	};
	PlatformCapabilities {
		os: String::from(std::env::consts::OS),
		arch: String::from(std::env::consts::ARCH),
		supports_env_read: supported,
		supports_env_write: supported,
		supports_collate: supported,
		supports_backup: supported,
		supports_recover: supported,
		supports_apply: supported,
		supports_auto_update: cfg!(any(
			target_os = "windows",
			target_os = "linux",
			target_os = "macos"
		)),
		note,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn sorts_values_case_insensitively_and_drops_empty_entries() {
		assert_eq!(
			sort_delimited_value(r"C:\b;C:\A;;C:\c", ';'),
			r"C:\A;C:\b;C:\c"
		);
		assert_eq!(
			sort_delimited_value("/usr/local/bin::/bin:/usr/bin", ':'),
			"/bin:/usr/bin:/usr/local/bin"
		);
		assert_eq!(sort_delimited_value("", ';'), "");
	}

	#[test]
	fn parses_environment_scope_names() {
		assert_eq!(
			EnvironmentVarsType::from_str("user").unwrap(),
			EnvironmentVarsType::USER
		);
		assert_eq!(
			EnvironmentVarsType::from_str("system").unwrap(),
			EnvironmentVarsType::SYSTEM
		);
		assert!(EnvironmentVarsType::from_str("global").is_err());
	}

	#[test]
	fn platform_capabilities_match_target() {
		let caps = platform_capabilities();
		assert_eq!(caps.os, std::env::consts::OS);
		assert_eq!(caps.arch, std::env::consts::ARCH);
		if cfg!(any(
			target_os = "windows",
			target_os = "linux",
			target_os = "macos"
		)) {
			assert!(caps.supports_env_write);
			assert!(caps.supports_env_read);
			assert!(caps.supports_collate);
			assert!(caps.supports_backup);
			assert!(caps.supports_recover);
			assert!(caps.supports_apply);
		} else {
			assert!(!caps.supports_env_write);
			assert!(caps.note.is_some());
		}
	}
}
