use scraper::{Html, Selector};
use url::Url;
use std::path::Path;
use crate::crawler::utils::{clean_url, check_with_base_url};


pub fn count_page_words(html: &str) -> u64 {
    let document = Html::parse_document(html);
    let mut word_count = 0;
    
    for text in document.root_element().text() {
        word_count += text
            .split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphabetic()))
            .filter(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_alphabetic()))
            .count() as u64;
    }
    
    word_count
}

pub fn extract_extension(url_str: &str) -> String {
    let parsed_url = Url::parse(url_str).ok();
    let extension = parsed_url
        .and_then(|u| u.path_segments().map(|c| c.last().unwrap_or("").to_string()))
        .and_then(|file_name| {
            Path::new(&file_name).extension().map(|ext| ext.to_string_lossy().to_string())
        })
        .unwrap_or_else(|| "html".to_string());

    extension
}

pub fn calculate_page_stats(url: &str, html_content: &str) -> (u64, String) {
    (count_page_words(html_content), extract_extension(url))
}

pub fn extract_valid_links(html: &str, current_url: &str, base_path: &str) -> Vec<String> {
    let mut next_urls = Vec::new();
    let document = Html::parse_document(html);
    
    // Unwrapping is safe here as the selector string is hardcoded and valid
    let selector = Selector::parse("a[href]").unwrap(); 
    
    for element in document.select(&selector) {
        if let Some(href) = element.value().attr("href") {
            if let Some(cleaned_url) = clean_url(current_url, href) {
                if check_with_base_url(base_path, &cleaned_url) {
                    next_urls.push(cleaned_url);
                }
            }
        }
    }
    
    next_urls
}