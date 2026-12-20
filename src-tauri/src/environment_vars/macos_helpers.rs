use super::posix::format_export_env_value;

pub const MANAGED_BLOCK_START: &str = "# >>> devenvlite >>>";
pub const MANAGED_BLOCK_END: &str = "# <<< devenvlite <<<";

pub fn is_valid_posix_env_key(key: &str) -> bool {
	let mut chars = key.chars();
	let Some(first) = chars.next() else {
		return false;
	};
	(first.is_ascii_alphabetic() || first == '_')
		&& chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

pub fn validate_shell_env_value(value: &str) -> Result<(), String> {
	if value.contains(['\0', '\n', '\r']) {
		Err(String::from("环境变量值不能包含换行符或空字符"))
	} else {
		Ok(())
	}
}

pub fn shell_single_quote(value: &str) -> String {
	format_export_env_value(value)
}

pub fn render_shell_source_block(env_file: &str) -> String {
	let path = shell_single_quote(env_file);
	format!("{MANAGED_BLOCK_START}\nif [ -f {path} ]; then\n    . {path}\nfi\n{MANAGED_BLOCK_END}")
}

fn find_block(lines: &[String]) -> Option<(usize, usize)> {
	let start = lines
		.iter()
		.position(|line| line.trim() == MANAGED_BLOCK_START)?;
	let end = lines
		.iter()
		.enumerate()
		.skip(start + 1)
		.find(|(_, line)| line.trim() == MANAGED_BLOCK_END)
		.map(|(index, _)| index)
		.unwrap_or(lines.len() - 1);
	Some((start, end))
}

pub fn upsert_managed_block(content: &str, block: &str) -> String {
	let mut lines: Vec<String> = content.lines().map(ToOwned::to_owned).collect();
	let block_lines: Vec<String> = block.lines().map(ToOwned::to_owned).collect();
	if let Some((start, end)) = find_block(&lines) {
		lines.splice(start..=end, block_lines);
	} else {
		lines.extend(block_lines);
	}
	let mut result = lines.join("\n");
	if !result.is_empty() {
		result.push('\n');
	}
	result
}

pub fn remove_managed_block(content: &str) -> String {
	let mut lines: Vec<String> = content.lines().map(ToOwned::to_owned).collect();
	let Some((start, end)) = find_block(&lines) else {
		return content.to_string();
	};
	lines.drain(start..=end);
	let mut result = lines.join("\n");
	if !result.is_empty() {
		result.push('\n');
	}
	result
}

pub fn render_launchctl_script(entries: &[(String, String)]) -> String {
	let mut output = String::from("#!/bin/sh\nset -eu\n");
	for (key, value) in entries {
		output.push_str(&format!(
			"/bin/launchctl setenv {} {} >/dev/null 2>&1 || true\n",
			shell_single_quote(key),
			shell_single_quote(value)
		));
	}
	output
}

pub fn render_system_launchctl_script(entries: &[(String, String)]) -> String {
	let mut output = String::from(
		"#!/bin/sh\nset -eu\nuser_file=\"${XDG_CONFIG_HOME:-$HOME/.config}/devenvlite/env\"\n",
	);
	for (key, value) in entries {
		let pattern = shell_single_quote(&format!("^export {key}="));
		output.push_str(&format!(
			"if [ -f \"$user_file\" ] && /usr/bin/grep -q {pattern} \"$user_file\"; then :; else /bin/launchctl setenv {} {} >/dev/null 2>&1 || true; fi\n",
			shell_single_quote(key),
			shell_single_quote(value)
		));
	}
	output
}

fn xml_escape(value: &str) -> String {
	value
		.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
		.replace('"', "&quot;")
		.replace('\'', "&apos;")
}

pub fn render_launch_agent_plist(label: &str, script_path: &str) -> String {
	format!(
		"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
		 <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
		 <plist version=\"1.0\">\n\
		 <dict>\n\
		 \t<key>Label</key>\n\
		 \t<string>{label}</string>\n\
		 \t<key>ProgramArguments</key>\n\
		 \t<array>\n\
		 \t\t<string>/bin/sh</string>\n\
		 \t\t<string>{script}</string>\n\
		 \t</array>\n\
		 \t<key>RunAtLoad</key>\n\
		 \t<true/>\n\
		 </dict>\n\
		 </plist>\n",
		label = xml_escape(label),
		script = xml_escape(script_path)
	)
}

pub fn applescript_admin_do_shell_script(command: &str) -> String {
	let escaped = command.replace('\\', "\\\\").replace('"', "\\\"");
	format!("do shell script \"{escaped}\" with administrator privileges")
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn validates_posix_keys_and_values() {
		assert!(is_valid_posix_env_key("PATH"));
		assert!(is_valid_posix_env_key("_private1"));
		assert!(!is_valid_posix_env_key(""));
		assert!(!is_valid_posix_env_key("1ABC"));
		assert!(!is_valid_posix_env_key("BAD-KEY"));
		assert!(!is_valid_posix_env_key("FOO BAR"));
		assert!(validate_shell_env_value("plain value").is_ok());
		assert!(validate_shell_env_value("line\nbreak").is_err());
		assert!(validate_shell_env_value("nul\0byte").is_err());
	}

	#[test]
	fn renders_shell_source_block_with_quoted_path() {
		let block = render_shell_source_block("/Users/a b/.config/devenvlite/env");
		assert_eq!(
			block,
			"# >>> devenvlite >>>\nif [ -f '/Users/a b/.config/devenvlite/env' ]; then\n    . '/Users/a b/.config/devenvlite/env'\nfi\n# <<< devenvlite <<<"
		);
	}

	#[test]
	fn upserts_replace_and_remove_managed_blocks() {
		let block = render_shell_source_block("/etc/devenvlite/env");
		let content = "# user config\nexport PATH='/bin'\n";
		let with_block = upsert_managed_block(content, &block);
		assert!(with_block.starts_with(content));
		assert!(with_block.contains(&block));
		assert_eq!(upsert_managed_block(&with_block, &block), with_block);

		let replaced =
			upsert_managed_block(&with_block, "# >>> devenvlite >>>\n# <<< devenvlite <<<");
		assert!(!replaced.contains("/etc/devenvlite/env"));
		assert_eq!(
			replaced,
			"# user config\nexport PATH='/bin'\n# >>> devenvlite >>>\n# <<< devenvlite <<<\n"
		);
		assert_eq!(remove_managed_block(&with_block), content);
		assert_eq!(remove_managed_block(content), content);
	}

	#[test]
	fn renders_user_launchctl_script_with_quoted_values() {
		let script =
			render_launchctl_script(&[(String::from("GREETING"), String::from("it's $HOME"))]);
		assert_eq!(
			script,
			"#!/bin/sh\nset -eu\n/bin/launchctl setenv 'GREETING' 'it'\\''s $HOME' >/dev/null 2>&1 || true\n"
		);
	}

	#[test]
	fn renders_system_launchctl_script_skipping_user_overrides() {
		let script =
			render_system_launchctl_script(&[(String::from("SYSTEM_ONLY"), String::from("value"))]);
		assert!(script.contains("user_file=\"${XDG_CONFIG_HOME:-$HOME/.config}/devenvlite/env\""));
		assert!(script.contains("grep -q '^export SYSTEM_ONLY='"));
		assert!(script.contains("/bin/launchctl setenv 'SYSTEM_ONLY' 'value'"));
	}

	#[test]
	fn renders_launch_agent_plist_with_xml_escaped_path() {
		let plist = render_launch_agent_plist(
			"io.github.ddki.devenvlite.env",
			"/Users/a&b/.config/devenvlite/apply-env.sh",
		);
		assert!(plist.contains("<string>io.github.ddki.devenvlite.env</string>"));
		assert!(plist.contains("/Users/a&amp;b/.config/devenvlite/apply-env.sh"));
		assert!(plist.contains("<key>RunAtLoad</key>"));
	}

	#[test]
	fn escapes_applescript_admin_command() {
		let script = applescript_admin_do_shell_script("/bin/sh '/tmp/a\"b\\c'");
		assert_eq!(
			script,
			"do shell script \"/bin/sh '/tmp/a\\\"b\\\\c'\" with administrator privileges"
		);
	}
}
