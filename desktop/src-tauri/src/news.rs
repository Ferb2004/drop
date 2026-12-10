use remote::{
    error::RemoteAccessError,
    requests::{generate_url, make_authenticated_get},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NewsAuthor {
    pub id: String,
    pub display_name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct NewsTag {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NewsArticle {
    pub id: String,
    pub title: String,
    pub description: String,
    pub content: String,
    pub tags: Vec<NewsTag>,
    pub image_object_id: Option<String>,
    pub published_at: String,
    pub author: Option<NewsAuthor>,
}

#[tauri::command]
pub async fn fetch_news(
    limit: Option<u32>,
    skip: Option<u32>,
) -> Result<Vec<NewsArticle>, RemoteAccessError> {
    let limit = limit.unwrap_or(10).to_string();
    let skip = skip.unwrap_or(0).to_string();

    let url = generate_url(
        &["/api/v1/client/news"],
        &[("limit", &limit), ("skip", &skip)],
    )?;
    let response = make_authenticated_get(url).await?;
    Ok(response.json().await?)
}
