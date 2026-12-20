use std::collections::{HashMap, HashSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, anyhow, bail};
use log::warn;

use super::macos_helpers::{
	applescript_admin_do_shell_script, is_valid_posix_env_key, remove_managed_block,
	render_launch_agent_plist, render_launchctl_script, render_shell_source_block,
	render_system_launchctl_script, shell_single_quote, upsert_managed_block,
	validate_shell_env_value,
};
use super::posix::{parse_env_file, update_export_env_file};
use super::{EnvironmentVars, EnvironmentVarsType, sort_delimited_value};

const USER_AGENT_LABEL: &str = "io.github.ddki.devenvlite.env";
const SYSTEM_AGENT_LABEL: &str = "io.github.ddki.devenvlite.system-env";
const SYSTEM_ENV_FILE: &str = "/etc/devenvlite/env";
const SYSTEM_APPLY_SCRIPT: &str = "/etc/devenvlite/apply-system-env.sh";
const SYSTEM_AGENT_PLIST: &str = "/Library/LaunchAgents/io.github.ddki.devenvlite.system-env.plist";
const SYSTEM_ZSHENV: &str = "/etc/zshenv";
const SYSTEM_PROFILE: &str = "/etc/profile";

pub struct MacosEnvironmentVars {
	pub env_type: EnvironmentVarsType,
}

fn home_dir() -> Result<PathBuf> {
	std::env::var_os("HOME")
		.filter(|value| !value.is_empty())
		.map(PathBuf::from)
		.ok_or_else(|| anyhow!("无法获取当前用户主目录"))
}

fn config_dir() -> Result<PathBuf> {
	if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()) {
		Ok(PathBuf::from(xdg))
	} else {
		Ok(home_dir()?.join(".config"))
	}
}

fn user_env_file() -> Result<PathBuf> {
	Ok(config_dir()?.join("devenvlite").join("env"))
}

fn user_apply_script() -> Result<PathBuf> {
	Ok(config_dir()?.join("devenvlite").join("apply-env.sh"))
}

fn user_agent_plist() -> Result<PathBuf> {
	Ok(home_dir()?
		.join("Library")
		.join("LaunchAgents")
		.join(format!("{USER_AGENT_LABEL}.plist")))
}

fn user_shell_rc_files() -> Result<Vec<PathBuf>> {
	let home = home_dir()?;
	let zsh_dir = std::env::var_os("ZDOTDIR")
		.filter(|value| !value.is_empty())
		.map(PathBuf::from)
		.unwrap_or_else(|| home.clone());
	Ok(vec![zsh_dir.join(".zshenv"), home.join(".bash_profile")])
}

fn read_optional_file(path: &Path) -> Result<Option<String>> {
	match fs::read_to_string(path) {
		Ok(content) => Ok(Some(content)),
		Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
		Err(error) => Err(anyhow!("读取 {} 失败: {error}", path.display())),
	}
}

fn parse_map_file(path: &Path) -> Result<HashMap<String, String>> {
	Ok(read_optional_file(path)?
		.map(|content| parse_env_file(&content).into_iter().collect())
		.unwrap_or_default())
}

fn write_error(path: &Path, error: std::io::Error) -> anyhow::Error {
	if error.kind() == std::io::ErrorKind::PermissionDenied {
		anyhow!("写入 {} 需要管理员权限: {error}", path.display())
	} else {
		anyhow!("写入 {} 失败: {error}", path.display())
	}
}

fn write_text_file(path: &Path, content: &str, mode: Option<u32>) -> Result<()> {
	if let Some(parent) = path.parent() {
		fs::create_dir_all(parent)
			.with_context(|| format!("创建目录 {} 失败", parent.display()))?;
	}
	if fs::symlink_metadata(path)
		.map(|metadata| metadata.file_type().is_symlink())
		.unwrap_or(false)
	{
		// 保留用户 dotfiles 常见的符号链接，直接写入目标文件。
		return fs::write(path, content).map_err(|error| write_error(path, error));
	}
	let temp = path.with_file_name(format!(".{}.tmp", ulid::Ulid::generate()));
	fs::write(&temp, content).map_err(|error| write_error(&temp, error))?;
	let permissions = mode.map(fs::Permissions::from_mode).or_else(|| {
		fs::metadata(path)
			.ok()
			.map(|metadata| metadata.permissions())
	});
	if let Some(permissions) = permissions {
		fs::set_permissions(&temp, permissions).map_err(|error| write_error(&temp, error))?;
	}
	if let Err(error) = fs::rename(&temp, path) {
		let _ = fs::remove_file(&temp);
		return Err(write_error(path, error));
	}
	Ok(())
}

fn remove_file_if_exists(path: &Path) -> Result<()> {
	match fs::remove_file(path) {
		Ok(()) => Ok(()),
		Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
		Err(error) => Err(write_error(path, error)),
	}
}

fn validate_updates(updates: &[(String, Option<String>)]) -> Result<()> {
	for (key, value) in updates {
		if !is_valid_posix_env_key(key) {
			bail!("无效的环境变量名称（macOS 仅支持字母、数字和下划线，且不能以数字开头）: {key}");
		}
		if let Some(value) = value {
			validate_shell_env_value(value).map_err(|message| anyhow!(message))?;
		}
	}
	Ok(())
}

fn run_launchctl(args: &[&str]) {
	match Command::new("/bin/launchctl").args(args).output() {
		Ok(output) if output.status.success() => {}
		Ok(output) => warn!(
			"launchctl {} 失败: {}",
			args.join(" "),
			String::from_utf8_lossy(&output.stderr).trim()
		),
		Err(error) => warn!("launchctl {} 启动失败: {error}", args.join(" ")),
	}
}

fn sync_launchctl_keys(
	keys: &HashSet<String>,
	user: &HashMap<String, String>,
	system: &HashMap<String, String>,
) {
	let mut sorted: Vec<&String> = keys.iter().collect();
	sorted.sort();
	for key in sorted {
		if let Some(value) = user.get(key).or_else(|| system.get(key)) {
			run_launchctl(&["setenv", key, value]);
		} else {
			run_launchctl(&["unsetenv", key]);
		}
	}
}

fn sorted_entries(entries: &[(String, String)]) -> Vec<(String, String)> {
	let mut sorted = entries.to_vec();
	sorted.sort_by(|(left_key, _), (right_key, _)| {
		left_key
			.to_lowercase()
			.cmp(&right_key.to_lowercase())
			.then_with(|| left_key.cmp(right_key))
	});
	sorted
}

fn run_admin_file_operations(
	installs: &[(PathBuf, String, u32)],
	removals: &[PathBuf],
) -> Result<()> {
	let stage = std::env::temp_dir().join(format!("devenvlite-{}", ulid::Ulid::generate()));
	fs::create_dir_all(&stage).context("创建管理员安装临时目录失败")?;
	let cleanup = || {
		let _ = fs::remove_dir_all(&stage);
	};
	let mut script = String::from(
		"#!/bin/sh\nset -eu\n/bin/mkdir -p '/etc/devenvlite' '/Library/LaunchAgents'\n",
	);
	for (index, (target, content, mode)) in installs.iter().enumerate() {
		let staged_path = stage.join(format!("file-{index}"));
		if let Err(error) = fs::write(&staged_path, content) {
			cleanup();
			return Err(anyhow!("准备管理员安装文件失败: {error}"));
		}
		let _ = fs::set_permissions(&staged_path, fs::Permissions::from_mode(0o600));
		script.push_str(&format!(
			"/usr/bin/install -m {:04o} {} {}\n",
			mode,
			shell_single_quote(&staged_path.to_string_lossy()),
			shell_single_quote(&target.to_string_lossy())
		));
	}
	for target in removals {
		script.push_str(&format!(
			"/bin/rm -f {}\n",
			shell_single_quote(&target.to_string_lossy())
		));
	}
	let script_path = stage.join("apply.sh");
	if let Err(error) = fs::write(&script_path, &script) {
		cleanup();
		return Err(anyhow!("准备管理员安装脚本失败: {error}"));
	}
	let _ = fs::set_permissions(&script_path, fs::Permissions::from_mode(0o700));
	let command = format!(
		"/bin/sh {}",
		shell_single_quote(&script_path.to_string_lossy())
	);
	let applescript = applescript_admin_do_shell_script(&command);
	let output = Command::new("/usr/bin/osascript")
		.arg("-e")
		.arg(applescript)
		.output();
	match output {
		Ok(output) if output.status.success() => {
			cleanup();
			Ok(())
		}
		Ok(output) => {
			cleanup();
			let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
			let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
			let detail = if !stderr.is_empty() {
				stderr
			} else if !stdout.is_empty() {
				stdout
			} else {
				format!("osascript 退出状态: {}", output.status)
			};
			Err(anyhow!(
				"修改系统环境变量需要管理员权限或授权已取消: {detail}"
			))
		}
		Err(error) => {
			cleanup();
			Err(anyhow!("无法请求管理员权限: {error}"))
		}
	}
}

impl MacosEnvironmentVars {
	fn read_user_map(&self) -> Result<HashMap<String, String>> {
		parse_map_file(&user_env_file()?)
	}

	fn read_system_map(&self) -> Result<HashMap<String, String>> {
		parse_map_file(Path::new(SYSTEM_ENV_FILE))
	}

	fn apply_changes(&self, updates: &[(String, Option<String>)]) -> Result<()> {
		match &self.env_type {
			EnvironmentVarsType::USER => self.apply_user_updates(updates),
			EnvironmentVarsType::SYSTEM => self.apply_system_updates(updates),
		}
	}

	fn apply_user_updates(&self, updates: &[(String, Option<String>)]) -> Result<()> {
		if updates.is_empty() {
			return Ok(());
		}
		validate_updates(updates)?;
		let env_file = user_env_file()?;
		let current = read_optional_file(&env_file)?.unwrap_or_default();
		let mut updated = current;
		for (key, value) in updates {
			updated = update_export_env_file(&updated, key, value.as_deref());
		}
		let entries: Vec<(String, String)> = parse_env_file(&updated);
		if entries.is_empty() {
			remove_file_if_exists(&env_file)?;
			remove_file_if_exists(&user_apply_script()?)?;
			remove_file_if_exists(&user_agent_plist()?)?;
			for rc in user_shell_rc_files()? {
				if let Some(content) = read_optional_file(&rc)? {
					let stripped = remove_managed_block(&content);
					if stripped != content {
						write_text_file(&rc, &stripped, None)?;
					}
				}
			}
		} else {
			let sorted = sorted_entries(&entries);
			write_text_file(&env_file, &updated, None)?;
			let apply_script = user_apply_script()?;
			write_text_file(
				&apply_script,
				&render_launchctl_script(&sorted),
				Some(0o755),
			)?;
			let apply_script_text = apply_script.to_string_lossy();
			write_text_file(
				&user_agent_plist()?,
				&render_launch_agent_plist(USER_AGENT_LABEL, &apply_script_text),
				Some(0o644),
			)?;
			let env_file_text = env_file.to_string_lossy();
			let block = render_shell_source_block(&env_file_text);
			for rc in user_shell_rc_files()? {
				let content = read_optional_file(&rc)?.unwrap_or_default();
				let next = upsert_managed_block(&content, &block);
				if next != content {
					write_text_file(&rc, &next, None)?;
				}
			}
		}
		let new_user: HashMap<String, String> = entries.into_iter().collect();
		let system = self.read_system_map().unwrap_or_default();
		let affected: HashSet<String> = updates.iter().map(|(key, _)| key.clone()).collect();
		sync_launchctl_keys(&affected, &new_user, &system);
		Ok(())
	}

	fn apply_system_updates(&self, updates: &[(String, Option<String>)]) -> Result<()> {
		if updates.is_empty() {
			return Ok(());
		}
		validate_updates(updates)?;
		let env_path = Path::new(SYSTEM_ENV_FILE);
		let current = read_optional_file(env_path)?.unwrap_or_default();
		let mut updated = current.clone();
		for (key, value) in updates {
			updated = update_export_env_file(&updated, key, value.as_deref());
		}
		let entries: Vec<(String, String)> = parse_env_file(&updated);
		let sorted = sorted_entries(&entries);
		let mut installs: Vec<(PathBuf, String, u32)> = Vec::new();
		let mut removals: Vec<PathBuf> = Vec::new();
		if entries.is_empty() {
			for target in [SYSTEM_ENV_FILE, SYSTEM_APPLY_SCRIPT, SYSTEM_AGENT_PLIST] {
				let path = PathBuf::from(target);
				if path.exists() {
					removals.push(path);
				}
			}
		} else {
			if updated != current {
				installs.push((env_path.to_path_buf(), updated.clone(), 0o644));
			}
			let script_path = PathBuf::from(SYSTEM_APPLY_SCRIPT);
			let script_content = render_system_launchctl_script(&sorted);
			if read_optional_file(&script_path)?.as_deref() != Some(script_content.as_str()) {
				installs.push((script_path, script_content, 0o755));
			}
			let plist_path = PathBuf::from(SYSTEM_AGENT_PLIST);
			let plist_content = render_launch_agent_plist(SYSTEM_AGENT_LABEL, SYSTEM_APPLY_SCRIPT);
			if read_optional_file(&plist_path)?.as_deref() != Some(plist_content.as_str()) {
				installs.push((plist_path, plist_content, 0o644));
			}
		}
		let block = if entries.is_empty() {
			None
		} else {
			Some(render_shell_source_block(SYSTEM_ENV_FILE))
		};
		for rc in [SYSTEM_ZSHENV, SYSTEM_PROFILE] {
			let path = PathBuf::from(rc);
			let original = read_optional_file(&path)?.unwrap_or_default();
			let next = match &block {
				Some(block) => upsert_managed_block(&original, block),
				None => remove_managed_block(&original),
			};
			if next != original {
				installs.push((path, next, 0o644));
			}
		}
		if !installs.is_empty() || !removals.is_empty() {
			run_admin_file_operations(&installs, &removals)?;
		}
		let new_system: HashMap<String, String> = entries.into_iter().collect();
		let user = self.read_user_map().unwrap_or_default();
		let affected: HashSet<String> = updates.iter().map(|(key, _)| key.clone()).collect();
		sync_launchctl_keys(&affected, &user, &new_system);
		Ok(())
	}
}

impl EnvironmentVars for MacosEnvironmentVars {
	fn read_envs(&self) -> Result<HashMap<String, String>> {
		match &self.env_type {
			EnvironmentVarsType::USER => self.read_user_map(),
			EnvironmentVarsType::SYSTEM => self.read_system_map(),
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
		self.apply_changes(&[(key.to_string(), Some(value.to_string()))])
	}

	fn set_many(&self, entries: &[(String, String)]) -> Result<()> {
		let updates: Vec<(String, Option<String>)> = entries
			.iter()
			.map(|(key, value)| (key.clone(), Some(value.clone())))
			.collect();
		self.apply_changes(&updates)
	}

	fn remove_key(&self, key: &str) -> Result<()> {
		self.apply_changes(&[(key.to_string(), None)])
	}

	fn remove_keys(&self, keys: Vec<String>) -> Result<()> {
		let updates: Vec<(String, Option<String>)> =
			keys.into_iter().map(|key| (key, None)).collect();
		self.apply_changes(&updates)
	}

	fn collate(&self, keys: Vec<String>) -> Result<()> {
		let envs = self.read_envs()?;
		let mut updates = Vec::new();
		for key in keys {
			if let Some(value) = envs.get(&key) {
				let sorted = sort_delimited_value(value, ':');
				if sorted != *value {
					updates.push((key, sorted));
				}
			}
		}
		self.set_many(&updates)
	}

	fn sort_value(&self, value: &str) -> Result<String> {
		Ok(sort_delimited_value(value, ':'))
	}
}
