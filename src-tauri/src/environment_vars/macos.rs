use std::collections::{HashMap, HashSet};

use anyhow::{Result, anyhow};

use super::{EnvironmentVars, EnvironmentVarsType};

pub struct MacosEnvironmentVars {
	pub env_type: EnvironmentVarsType,
}

impl MacosEnvironmentVars {
	fn unsupported(&self) -> anyhow::Error {
		anyhow!("macOS 暂不支持修改系统环境变量（scope: {}）", self.env_type)
	}
}

impl EnvironmentVars for MacosEnvironmentVars {
	fn read_envs(&self) -> Result<HashMap<String, String>> {
		Err(self.unsupported())
	}

	fn get_keys(&self) -> Result<HashSet<String>> {
		Err(self.unsupported())
	}

	fn get_value(&self, _key: &str) -> Result<String> {
		Err(self.unsupported())
	}

	fn set(&self, _key: &str, _value: &str) -> Result<()> {
		Err(self.unsupported())
	}

	fn remove_key(&self, _key: &str) -> Result<()> {
		Err(self.unsupported())
	}

	fn remove_keys(&self, _keys: Vec<String>) -> Result<()> {
		Err(self.unsupported())
	}

	fn collate(&self, _keys: Vec<String>) -> Result<()> {
		Err(self.unsupported())
	}

	fn sort_value(&self, _value: &str) -> Result<String> {
		Err(self.unsupported())
	}
}
