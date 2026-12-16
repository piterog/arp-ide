const SENSITIVE_KEYS: &[&str] = &[
    "api_key",
    "apikey",
    "authorization",
    "credential",
    "password",
    "passwd",
    "private_key",
    "secret",
    "token",
];

/// Redact common secret assignments and authorization strings before user-facing diagnostics.
/// Callers must never pass an environment dump or raw process environment to a logger.
pub fn redact_text(input: &str) -> String {
    let mut output = input.to_owned();
    redact_assignments(&mut output);
    redact_bearer_values(&mut output);
    redact_uri_userinfo(&mut output);
    output
}

fn redact_assignments(text: &mut String) {
    let bytes = text.as_bytes();
    let mut ranges = Vec::new();
    for index in 0..bytes.len() {
        if index > 0 && is_key_character(bytes[index - 1]) {
            continue;
        }
        for key in SENSITIVE_KEYS {
            let end = index + key.len();
            if end > bytes.len() || !bytes[index..end].eq_ignore_ascii_case(key.as_bytes()) {
                continue;
            }
            if end < bytes.len() && is_key_character(bytes[end]) {
                continue;
            }
            let mut value_start = end;
            if index > 0
                && matches!(bytes[index - 1], b'\'' | b'"')
                && bytes.get(value_start) == Some(&bytes[index - 1])
            {
                value_start += 1;
            }
            while value_start < bytes.len() && bytes[value_start].is_ascii_whitespace() {
                value_start += 1;
            }
            if value_start == bytes.len() || !matches!(bytes[value_start], b'=' | b':') {
                continue;
            }
            value_start += 1;
            while value_start < bytes.len()
                && (bytes[value_start].is_ascii_whitespace()
                    || matches!(bytes[value_start], b'\'' | b'"'))
            {
                value_start += 1;
            }
            let mut value_end = value_start;
            while value_end < bytes.len()
                && !bytes[value_end].is_ascii_whitespace()
                && !matches!(bytes[value_end], b',' | b';' | b'\'' | b'"')
            {
                value_end += 1;
            }
            if value_start < value_end {
                ranges.push((value_start, value_end));
            }
            break;
        }
    }
    for (start, end) in ranges.into_iter().rev() {
        text.replace_range(start..end, "[redacted]");
    }
}

fn is_key_character(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn redact_bearer_values(text: &mut String) {
    let lower = text.to_ascii_lowercase();
    let mut ranges = Vec::new();
    let mut offset = 0;
    while let Some(relative) = lower[offset..].find("bearer ") {
        let start = offset + relative + "bearer ".len();
        let end = text[start..]
            .find(char::is_whitespace)
            .map_or(text.len(), |relative_end| start + relative_end);
        if start < end {
            ranges.push((start, end));
        }
        offset = end.max(start);
        if offset >= text.len() {
            break;
        }
    }
    for (start, end) in ranges.into_iter().rev() {
        text.replace_range(start..end, "[redacted]");
    }
}

fn redact_uri_userinfo(text: &mut String) {
    let mut ranges = Vec::new();
    let mut offset = 0;
    while let Some(relative_scheme) = text[offset..].find("://") {
        let authority_start = offset + relative_scheme + 3;
        let authority_end = text[authority_start..]
            .find(|character: char| {
                character.is_whitespace() || matches!(character, '/' | '?' | '#')
            })
            .map_or(text.len(), |relative_end| authority_start + relative_end);
        if let Some(at_relative) = text[authority_start..authority_end].find('@') {
            let at = authority_start + at_relative;
            if let Some(colon_relative) = text[authority_start..at].find(':') {
                let password_start = authority_start + colon_relative + 1;
                if password_start < at {
                    ranges.push((authority_start, at));
                }
            }
        }
        offset = authority_end;
        if offset >= text.len() {
            break;
        }
    }
    for (start, end) in ranges.into_iter().rev() {
        text.replace_range(start..end, "[redacted]");
    }
}

#[cfg(test)]
mod tests {
    use super::redact_text;

    #[test]
    fn redacts_sensitive_assignments_bearer_tokens_and_uri_passwords() {
        let redacted = redact_text(
            "PASSWORD='s3cr3t' API_KEY=abc Bearer eyJhbGci https://alice:pass@example.test/path",
        );
        assert!(!redacted.contains("s3cr3t"));
        assert!(!redacted.contains("abc"));
        assert!(!redacted.contains("eyJhbGci"));
        assert!(!redacted.contains("alice:pass"));
        assert!(redacted.contains("PASSWORD='[redacted]'"));
        assert!(redacted.contains("https://[redacted]@example.test/path"));
    }

    #[test]
    fn leaves_non_secret_diagnostics_readable() {
        assert_eq!(
            redact_text("failed to open src/main.php with exit code 2"),
            "failed to open src/main.php with exit code 2"
        );
    }

    #[test]
    fn quoted_json_keys_do_not_expose_secret_values() {
        let text = redact_text(r#"{"password":"fake-json-secret","API_KEY": "fake-key"}"#);
        assert!(!text.contains("fake-json-secret"));
        assert!(!text.contains("fake-key"));
        assert!(text.contains("[redacted]"));
    }
}
