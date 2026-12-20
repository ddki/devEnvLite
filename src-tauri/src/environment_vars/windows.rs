use std::collections::{HashMap, HashSet};

use log::{error, info};
use winreg::{
	RegKey,
	enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE},
};

use super::{EnvironmentVars, EnvironmentVarsType, sort_delimited_value};

const SYSTEM_SUB_HKEY: &str = "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment";
const USER_SUB_HKEY: &str = "Environment";

pub struct WindowEnvironmentVars {
	pub env_type: EnvironmentVarsType,
}

impl WindowEnvironmentVars {
	fn root_key(&self) -> winreg::RegKey {
		if self.env_type == EnvironmentVarsType::SYSTEM {
			RegKey::predef(HKEY_LOCAL_MACHINE)
		} else {
			RegKey::predef(HKEY_CURRENT_USER)
		}
	}

	fn sub_key(&self) -> &'static str {
		if self.env_type == EnvironmentVarsType::SYSTEM {
			SYSTEM_SUB_HKEY
		} else {
			USER_SUB_HKEY
		}
	}

	fn open_read(&self) -> anyhow::Result<RegKey> {
		self.root_key()
			.open_subkey(self.sub_key())
			.map_err(|e| self.permission_error(e))
	}

	fn open_write(&self, flags: u32) -> anyhow::Result<RegKey> {
		self.root_key()
			.open_subkey_with_flags(self.sub_key(), flags)
			.map_err(|e| self.permission_error(e))
	}

	fn permission_error(&self, error: std::io::Error) -> anyhow::Error {
		if self.env_type == EnvironmentVarsType::SYSTEM
			&& error.kind() == std::io::ErrorKind::PermissionDenied
		{
			anyhow::anyhow!("修改系统环境变量需要管理员权限: {error}")
		} else {
			anyhow::anyhow!("访问环境变量注册表失败: {error}")
		}
	}
}

impl EnvironmentVars for WindowEnvironmentVars {
	fn read_envs(&self) -> anyhow::Result<HashMap<String, String>> {
		info!("{:?}", self.env_type);
		let key = self.open_read()?;
		let mut keys = HashMap::new();
		for (name, value) in key.enum_values().filter_map(|x| x.ok()) {
			keys.insert(name, value.to_string());
		}
		let mut key_list: Vec<String> = keys.keys().cloned().collect();
		key_list.sort_by_key(|item| item.to_lowercase());
		let mut ordered = HashMap::new();
		for item_key in key_list {
			ordered.insert(item_key.clone(), keys[&item_key].clone());
		}
		Ok(ordered)
	}

	fn get_keys(&self) -> anyhow::Result<HashSet<String>> {
		info!("{:?}", self.env_type);
		let key = self.open_read()?;
		let mut keys = HashSet::new();
		for (name, _value) in key.enum_values().filter_map(|x| x.ok()) {
			keys.insert(name);
		}
		Ok(keys)
	}

	fn get_value(&self, key: &str) -> anyhow::Result<String> {
		let env_key = self.open_read()?;
		Ok(env_key.get_value(key)?)
	}

	fn set(&self, key: &str, value: &str) -> anyhow::Result<()> {
		if key.trim().is_empty() || key.contains('=') || key.contains('\0') {
			anyhow::bail!("无效的环境变量名称: {key}");
		}
		let env_key = self.open_write(winreg::enums::KEY_SET_VALUE)?;
		env_key.set_value(key, &value)?;
		Ok(())
	}

	fn remove_key(&self, key: &str) -> anyhow::Result<()> {
		let env_key = self.open_write(winreg::enums::KEY_SET_VALUE)?;
		env_key.delete_value(key)?;
		Ok(())
	}

	fn remove_keys(&self, keys: Vec<String>) -> anyhow::Result<()> {
		for key in &keys {
			self.remove_key(key)?;
		}
		Ok(())
	}

	fn collate(&self, keys: Vec<String>) -> anyhow::Result<()> {
		info!(
			"整理环境变量 keys = {:?}, env_type = {:?}",
			keys, self.env_type
		);
		let env_key = self.open_write(winreg::enums::KEY_SET_VALUE)?;
		for result in env_key.enum_values() {
			match result {
				Ok((key, value)) => {
					if keys.contains(&key) {
						match self.sort_value(&value.to_string()) {
							Ok(sorted) => {
								if sorted != value.to_string() {
									env_key.set_value(&key, &sorted)?;
								}
							}
							Err(e) => {
								error!("整理环境变量[{:?}] 错误 = {:?}", self.env_type, e);
								return Err(e);
							}
						}
					}
				}
				Err(e) => {
					error!("整理环境变量[{:?}] 错误 = {:?}", self.env_type, e);
					return Err(e.into());
				}
			}
		}
		Ok(())
	}

	fn sort_value(&self, value: &str) -> anyhow::Result<String> {
		Ok(sort_delimited_value(value, ';'))
	}
}
