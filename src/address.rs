use crate::{DEFAULT_SEARCH_PROVIDER, HOME_PAGE_URL, SETTINGS_PAGE_URL};

pub fn normalize_address(input: &str, search_provider: &str) -> Result<String, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("Enter a web address or search terms".into());
    }
    if input == HOME_PAGE_URL || input == "lumen://home/" {
        return Ok(HOME_PAGE_URL.to_string());
    }
    if input == SETTINGS_PAGE_URL || input == "lumen://settings/" {
        return Ok(SETTINGS_PAGE_URL.to_string());
    }
    if input.starts_with("https://") || input.starts_with("http://") || input.starts_with("file://")
    {
        return Ok(input.to_string());
    }
    if input.contains("://") || input.starts_with("javascript:") || input.starts_with("data:") {
        return Err("That address scheme is not supported".into());
    }
    let looks_like_domain = !input.chars().any(char::is_whitespace)
        && (input == "localhost"
            || input.starts_with("localhost:")
            || input.parse::<std::net::IpAddr>().is_ok()
            || input.contains('.'));
    if looks_like_domain {
        return Ok(format!("https://{input}"));
    }
    let provider = if search_provider.contains("{query}") {
        search_provider
    } else {
        DEFAULT_SEARCH_PROVIDER
    };
    Ok(provider.replace("{query}", &urlencoding(input)))
}

fn urlencoding(input: &str) -> String {
    input
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            b' ' => "+".into(),
            other => format!("%{other:02X}"),
        })
        .collect()
}
