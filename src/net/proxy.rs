use std::path::Path;

pub fn load() -> Option<String> {
    let text = std::fs::read_to_string(Path::new(crate::support::consts::PROXY_FILE)).ok()?;
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    Some(line.to_string())
}

pub fn masked(proxy: &str) -> String {
    let value = proxy.split("://").last().unwrap_or(proxy);
    let after = value.split('@').next_back().unwrap_or(value);
    let mut parts = after.split(':');
    let host = parts.next().unwrap_or("");
    let port = parts.next().unwrap_or("");
    let octets: Vec<&str> = host.split('.').collect();
    let masked_host = if octets.len() == 4 {
        format!("{}*****{}", octets[0], octets[3])
    } else if host.len() > 4 {
        format!("{}*****{}", &host[..2], &host[host.len() - 2..])
    } else {
        String::from("***")
    };
    if port.is_empty() {
        format!("http://user:pass@{}", masked_host)
    } else {
        format!("http://user:pass@{}:{}", masked_host, port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ipv4_proxy_is_masked() {
        assert_eq!(
            masked("http://user:pass@203.0.113.7:1080"),
            "http://user:pass@203*****7:1080"
        );
    }
}
