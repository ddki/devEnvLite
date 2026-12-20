use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};

use super::posix::{merge_env_files, parse_env_file, update_env_file};
use super::{EnvironmentVars, EnvironmentVarsType, sort_delimited_value};

const SYSTEM_ENVIRONMENT_FILE: &str = "/etc/environment";
const MANAGED_FILE_NAME: &str = "devenvlite.conf";

pub struct LinuxEnvironmentVars {
	pub env_type: EnvironmentVarsType,
}

fn environment_d_dir() -> PathBuf {
	if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()) {
		PathBuf::from(xdg).join("environment.d")
	} else {
		PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
			.join(".config")
			.join("environment.d")
	}
}

fn user_environment_files() -> Vec<PathBuf> {
	let dir = environment_d_dir();
	let Ok(entries) = fs::read_dir(&dir) else {
		return Vec::new();
	};
	let mut files: Vec<PathBuf> = entries
		.flatten()
		.map(|entry| entry.path())
		.filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("conf"))
		.collect();
	files.sort();
	files
}

fn read_optional_file(path: &Path) -> Result<String> {
	match fs::read_to_string(path) {
		Ok(content) => Ok(content),
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
		Err(e) => Err(anyhow!("读取 {} 失败: {e}", path.display())),
	}
}

fn write_environment_file(path: &Path, content: &str) -> Result<()> {
	if let Some(parent) = path.parent() {
		fs::create_dir_all(parent)
			.with_context(|| format!("创建目录 {} 失败", parent.display()))?;
	}
	fs::write(path, content).map_err(|e| {
		if e.kind() == std::io::ErrorKind::PermissionDenied {
			anyhow!("写入 {} 需要管理员权限: {e}", path.display())
		} else {
			anyhow!("写入 {} 失败: {e}", path.display())
		}
	})
}

impl LinuxEnvironmentVars {
	fn managed_user_file(&self) -> PathBuf {
		environment_d_dir().join(MANAGED_FILE_NAME)
	}

	fn read_user_envs(&self) -> Result<HashMap<String, String>> {
		let contents: Vec<String> = user_environment_files()
			.into_iter()
			.filter_map(|path| fs::read_to_string(path).ok())
			.collect();
		Ok(merge_env_files(&contents))
	}

	fn read_system_envs(&self) -> Result<HashMap<String, String>> {
		let content = read_optional_file(Path::new(SYSTEM_ENVIRONMENT_FILE))?;
		Ok(parse_env_file(&content).into_iter().collect())
	}

	fn update_user_env(&self, key: &str, value: Option<&str>) -> Result<()> {
		let path = self.managed_user_file();
		let content = read_optional_file(&path)?;
		let updated = update_env_file(&content, key, value);
		if updated != content {
			write_environment_file(&path, &updated)?;
		}
		Ok(())
	}

	fn update_system_env(&self, key: &str, value: Option<&str>) -> Result<()> {
		let path = Path::new(SYSTEM_ENVIRONMENT_FILE);
		let content = read_optional_file(path)?;
		let updated = update_env_file(&content, key, value);
		if updated != content {
			write_environment_file(path, &updated)?;
		}
		Ok(())
	}
}

impl EnvironmentVars for LinuxEnvironmentVars {
	fn read_envs(&self) -> Result<HashMap<String, String>> {
		match self.env_type {
			EnvironmentVarsType::USER => self.read_user_envs(),
			EnvironmentVarsType::SYSTEM => self.read_system_envs(),
		}
	}

	fn get_keys(&self) -> Result<HashSet<String>> {
		Ok(self.read_envs()?.into_keys().collect())
	}

	fn get_value(&self, key: &str) -> Result<String> {
		self.read_envs()?
			.remove(key)
			.ok_or_else(|| anyhow!("没有找到环境变量 {key}"))
	}

	fn set(&self, key: &str, value: &str) -> Result<()> {
		if key.trim().is_empty() || key.contains('=') || key.contains('\0') {
			return Err(anyhow!("无效的环境变量名称: {key}"));
		}
		match self.env_type {
			EnvironmentVarsType::USER => self.update_user_env(key, Some(value)),
			EnvironmentVarsType::SYSTEM => self.update_system_env(key, Some(value)),
		}
	}

	fn remove_key(&self, key: &str) -> Result<()> {
		match self.env_type {
			EnvironmentVarsType::USER => {
				// 用户可能把键写在任意 environment.d 文件中，全部移除后再清理受管文件。
				for path in user_environment_files() {
					let content = read_optional_file(&path)?;
					let updated = update_env_file(&content, key, None);
					if updated != content {
						write_environment_file(&path, &updated)?;
					}
				}
				Ok(())
			}
			EnvironmentVarsType::SYSTEM => self.update_system_env(key, None),
		}
	}

	fn remove_keys(&self, keys: Vec<String>) -> Result<()> {
		for key in keys {
			self.remove_key(&key)?;
		}
		Ok(())
	}

	fn collate(&self, keys: Vec<String>) -> Result<()> {
		let envs = self.read_envs()?;
		for key in keys {
			if let Some(value) = envs.get(&key) {
				let sorted = sort_delimited_value(value, ':');
				if sorted != *value {
					self.set(&key, &sorted)?;
				}
			}
		}
		Ok(())
	}

	fn sort_value(&self, value: &str) -> Result<String> {
		Ok(sort_delimited_value(value, ':'))
	}
}
