use std::collections::HashMap;

fn unquote(raw: &str) -> String {
	let trimmed = raw.trim();
	if trimmed.len() >= 2 {
		let bytes = trimmed.as_bytes();
		let first = bytes[0] as char;
		let last = bytes[bytes.len() - 1] as char;
		if (first == '"' && last == '"') || (first == '\'' && last == '\'') {
			let inner = &trimmed[1..trimmed.len() - 1];
			return if first == '"' {
				inner.replace("\\\"", "\"").replace("\\\\", "\\")
			} else {
				inner.to_string()
			};
		}
	}
	trimmed.to_string()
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

/// Parse `KEY=VALUE` lines, ignoring comments and blank or malformed lines.
pub fn parse_env_file(content: &str) -> Vec<(String, String)> {
	let mut entries = Vec::new();
	for line in content.lines() {
		let trimmed = line.trim();
		if trimmed.is_empty() || trimmed.starts_with('#') {
			continue;
		}
		let Some((key, value)) = trimmed.split_once('=') else {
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
pub fn update_env_file(content: &str, key: &str, value: Option<&str>) -> String {
	let mut replaced = Vec::new();
	let mut found = false;
	for line in content.lines() {
		let trimmed = line.trim();
		let matches = !trimmed.starts_with('#')
			&& trimmed
				.split_once('=')
				.map(|(existing, _)| existing.trim() == key)
				.unwrap_or(false);
		if matches {
			found = true;
			if let Some(new_value) = value {
				replaced.push(format!("{key}={}", format_env_value(new_value)));
			}
		} else {
			replaced.push(line.to_string());
		}
	}
	if let Some(new_value) = value
		&& !found
	{
		replaced.push(format!("{key}={}", format_env_value(new_value)));
	}
	let mut result = replaced.join("\n");
	if !result.is_empty() && content.ends_with('\n') {
		result.push('\n');
	}
	result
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
}
