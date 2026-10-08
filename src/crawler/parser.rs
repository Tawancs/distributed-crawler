use scraper::{Html, Selector};
use url::Url;
use std::path::Path;
use crate::crawler::utils::{clean_url, check_with_base_url};


pub fn count_page_words(html: &str) -> u64 {
    let document = Html::parse_document(html);
    let mut word_count = 0;
    
    for node in document.root_element().descendants() {
        // Only process actual Text nodes
        if let Some(text_node) = node.value().as_text() {

            let inside_code = node.ancestors().any(|ancestor| {
                ancestor
                    .value()
                    .as_element()
                    .is_some_and(|elem| elem.name() == "script" || elem.name() == "style")
            });

            if inside_code {
                continue;
            }
            word_count += text_node
                                .split_whitespace()
                                .filter(|w| w.starts_with(|c: char| c.is_ascii_lowercase()))
                                .count() as u64;
        }
    }
    
    word_count
}

pub fn extract_extension(url_str: &str, content_type: &str) -> String {
    if content_type.to_lowercase().contains("text/html") {
        return "html".to_string();
    }

    let parsed_url = Url::parse(url_str).ok();
    let extension = parsed_url
        .and_then(|u| u.path_segments().map(|c| c.last().unwrap_or("").to_string()))
        .and_then(|file_name| {
            Path::new(&file_name).extension().map(|ext| ext.to_string_lossy().to_string())
        })
        .unwrap_or_else(|| "html".to_string());

    extension.to_lowercase()
}

pub fn calculate_page_stats(url: &str, html_content: &str, content_type: &str) -> (u64, String) {
    (count_page_words(html_content), extract_extension(url, content_type))
}

pub fn extract_valid_links(html: &str, current_url: &str, base_path: &str) -> Vec<String> {
    let mut next_urls = Vec::new();
    let document = Html::parse_document(html);
    
    // Unwrapping is safe here as the selector string is hardcoded and valid
    let selector = Selector::parse("a[href], link[href], img[src], script[src]").unwrap();
    
    for element in document.select(&selector) {
        if let Some(href) = element.value().attr("href").or_else(|| element.value().attr("src")) {
            if let Some(cleaned_url) = clean_url(current_url, href) {
                if check_with_base_url(base_path, &cleaned_url) {
                    next_urls.push(cleaned_url);
                }
            }
        }
    }
    
    next_urls
}