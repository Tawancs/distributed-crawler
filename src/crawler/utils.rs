use url::Url;

pub fn clean_url(base: &str, href: &str) -> Option<String> {
    let base_url = Url::parse(base).ok()?;
    let mut resolved_url = base_url.join(href).ok()?;
    resolved_url.set_fragment(None);
    Some(resolved_url.into())
}

pub fn check_with_base_url(base_path: &str, target_url: &str) -> bool {
    target_url.starts_with(base_path)
}