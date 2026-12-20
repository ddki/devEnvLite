use std::collections::HashMap;

fn unquote(raw: &str) -> String {
	let trimmed = raw.trim();
	let mut output = String::new();
	let mut chars = trimmed.chars().peekable();
	while let Some(ch) = chars.next() {
		match ch {
			'\'' => {
				for inner in chars.by_ref() {
					if inner == '\'' {
						break;
					}
					output.push(inner);
				}
			}
			'"' => {
				while let Some(inner) = chars.next() {
					match inner {
						'"' => break,
						'\\' => {
							if let Some(escaped) = chars.next() {
								match escaped {
									'"' | '\\' | '$' | '`' => output.push(escaped),
									other => {
										output.push('\\');
										output.push(other);
									}
								}
							} else {
								output.push('\\');
							}
						}
						other => output.push(other),
					}
				}
			}
			'\\' => {
				if let Some(escaped) = chars.next() {
					output.push(escaped);
				} else {
					output.push('\\');
				}
			}
			other => output.push(other),
		}
	}
	output
}

pub fn format_env_value(value: &str) -> String {
	let needs_quote = value.is_empty()
		|| value
			.chars()
			.any(|c| c.is_whitespace() || matches!(c, '#' | '"' | '\'' | '\\'));
	if needs_quote {
		format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
	} else {
		value.to_string()
	}
}

/// Format a value that will be sourced by POSIX shells.
pub fn format_export_env_value(value: &str) -> String {
	format!("'{}'", value.replace('\'', "'\\''"))
}

fn strip_export_prefix(line: &str) -> &str {
	if let Some(rest) = line.strip_prefix("export")
		&& rest.chars().next().is_some_and(char::is_whitespace)
	{
		rest.trim_start()
	} else {
		line
	}
}

/// Parse `KEY=VALUE` lines, ignoring comments and blank or malformed lines.
pub fn parse_env_file(content: &str) -> Vec<(String, String)> {
	let mut entries = Vec::new();
	for line in content.lines() {
		let trimmed = line.trim();
		if trimmed.is_empty() || trimmed.starts_with('#') {
			continue;
		}
		let assignment = strip_export_prefix(trimmed);
		let Some((key, value)) = assignment.split_once('=') else {
			continue;
		};
		let key = key.trim();
		if key.is_empty() {
			continue;
		}
		entries.push((key.to_string(), unquote(value)));
	}
	entries
}

pub fn merge_env_files(contents: &[String]) -> HashMap<String, String> {
	let mut merged = HashMap::new();
	for content in contents {
		for (key, value) in parse_env_file(content) {
			merged.insert(key, value);
		}
	}
	merged
}

/// Update or remove a key while preserving comments and unrelated lines.
pub fn update_env_file_with<F>(
	content: &str,
	key: &str,
	value: Option<&str>,
	format_line: F,
) -> String
where
	F: Fn(&str, &str) -> String,
{
	let mut replaced = Vec::new();
	let mut found = false;
	for line in content.lines() {
		let trimmed = line.trim();
		let matches = !trimmed.starts_with('#')
			&& strip_export_prefix(trimmed)
				.split_once('=')
				.map(|(existing, _)| existing.trim() == key)
				.unwrap_or(false);
		if matches {
			found = true;
			if let Some(new_value) = value {
				replaced.push(format_line(key, new_value));
			}
		} else {
			replaced.push(line.to_string());
		}
	}
	if let Some(new_value) = value
		&& !found
	{
		replaced.push(format_line(key, new_value));
	}
	let mut result = replaced.join("\n");
	if !result.is_empty() && content.ends_with('\n') {
		result.push('\n');
	}
	result
}

pub fn update_env_file(content: &str, key: &str, value: Option<&str>) -> String {
	update_env_file_with(content, key, value, |key, new_value| {
		format!("{key}={}", format_env_value(new_value))
	})
}

/// Update an env file that is sourced by POSIX shells (`export KEY='VALUE'`).
pub fn update_export_env_file(content: &str, key: &str, value: Option<&str>) -> String {
	update_env_file_with(content, key, value, |key, new_value| {
		format!("export {key}={}", format_export_env_value(new_value))
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn parses_comments_quotes_and_equals_values() {
		let content = "# comment\n\nPATH=/usr/bin:/bin\nQUOTED=\"hello world\"\nSINGLE='a=b'\nEMPTY=\nINVALID\n";
		assert_eq!(
			parse_env_file(content),
			vec![
				("PATH".to_string(), "/usr/bin:/bin".to_string()),
				("QUOTED".to_string(), "hello world".to_string()),
				("SINGLE".to_string(), "a=b".to_string()),
				("EMPTY".to_string(), String::new()),
			]
		);
	}

	#[test]
	fn merges_files_with_later_override() {
		let merged = merge_env_files(&[
			"PATH=/bin\nFOO=one\n".to_string(),
			"FOO=two\nBAR=three\n".to_string(),
		]);
		assert_eq!(merged.get("PATH").map(String::as_str), Some("/bin"));
		assert_eq!(merged.get("FOO").map(String::as_str), Some("two"));
		assert_eq!(merged.get("BAR").map(String::as_str), Some("three"));
	}

	#[test]
	fn updates_existing_key_and_preserves_comments() {
		let content = "# keep\nFOO=old\nBAR=keep\n";
		let updated = update_env_file(content, "FOO", Some("new value"));
		assert_eq!(updated, "# keep\nFOO=\"new value\"\nBAR=keep\n");
	}

	#[test]
	fn appends_missing_key_with_newline() {
		assert_eq!(update_env_file("A=1\n", "B", Some("2")), "A=1\nB=2\n");
		assert_eq!(update_env_file("", "B", Some("2")), "B=2");
	}

	#[test]
	fn removes_key_and_leaves_other_lines() {
		let updated = update_env_file("# c\nA=1\nB=2\nA=3\n", "A", None);
		assert_eq!(updated, "# c\nB=2\n");
	}

	#[test]
	fn formats_values_needing_quotes() {
		assert_eq!(format_env_value("plain/value:1"), "plain/value:1");
		assert_eq!(format_env_value("hello world"), "\"hello world\"");
		assert_eq!(format_env_value("a\"b"), "\"a\\\"b\"");
		assert_eq!(format_env_value(""), "\"\"");
	}

	#[test]
	fn parses_export_lines_and_shell_quoting() {
		let content = "export FOO='bar'\nexport PATH='/opt/bin:/usr/bin'\nSINGLE='it'\\''s'\nexport QUOTED=\"a\\$b\\`c\"\n";
		assert_eq!(
			parse_env_file(content),
			vec![
				("FOO".to_string(), "bar".to_string()),
				("PATH".to_string(), "/opt/bin:/usr/bin".to_string()),
				("SINGLE".to_string(), "it's".to_string()),
				("QUOTED".to_string(), "a$b`c".to_string()),
			]
		);
	}

	#[test]
	fn writes_export_lines_and_round_trips_special_values() {
		let value = "it's $HOME \"quoted\" \\path";
		let updated = update_export_env_file("# keep\nexport FOO='old'\n", "FOO", Some(value));
		assert_eq!(
			updated,
			"# keep\nexport FOO='it'\\''s $HOME \"quoted\" \\path'\n"
		);
		let parsed = parse_env_file(&updated);
		assert_eq!(parsed, vec![("FOO".to_string(), value.to_string())]);
	}

	#[test]
	fn removes_export_line_and_appends_missing_key() {
		let removed = update_export_env_file("# c\nexport A='1'\nB=2\n", "A", None);
		assert_eq!(removed, "# c\nB=2\n");
		let appended = update_export_env_file("A=1\n", "B", Some("two words"));
		assert_eq!(appended, "A=1\nexport B='two words'\n");
	}

	#[test]
	fn formats_export_values_with_single_quotes() {
		assert_eq!(format_export_env_value("plain/value:1"), "'plain/value:1'");
		assert_eq!(format_export_env_value("it's"), "'it'\\''s'");
		assert_eq!(format_export_env_value("$HOME"), "'$HOME'");
	}
}
