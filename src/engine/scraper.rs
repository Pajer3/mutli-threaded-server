use scraper::{Html, Selector};
use reqwest::Client;

pub struct ScraperRes {
    pub success: bool,
    pub data: Vec<String>
}

pub async fn run_scraper(url: &str) -> Result<ScraperRes, reqwest::Error> {
    let client = Client::new();
    let mut content: Vec<String> = Vec::new();
    let res = client
    .get(url)
    .send()
    .await?
    .text()
    .await?;
    let document = Html::parse_document(&res);
    let selector = Selector::parse("body").unwrap();

    for element in document.select(&selector) {
        for text in element.text() {
            let text = text.trim();
            // if !text.is_empty() {
                content.push(text.to_string())
            // }
        }
    }


    Ok(ScraperRes { success: true, data: content })
}