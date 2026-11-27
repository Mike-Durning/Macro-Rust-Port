use serde::{Serialize, de::DeserializeOwned};
pub async fn get<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    decode(
        gloo_net::http::Request::get(path)
            .send()
            .await
            .map_err(|e| e.to_string())?,
    )
    .await
}
pub async fn post<T: DeserializeOwned>(path: &str, body: &impl Serialize) -> Result<T, String> {
    let request = gloo_net::http::Request::post(path)
        .header("X-MacroPad-Request", "1")
        .json(body)
        .map_err(|e| e.to_string())?;
    decode(request.send().await.map_err(|e| e.to_string())?).await
}
async fn decode<T: DeserializeOwned>(response: gloo_net::http::Response) -> Result<T, String> {
    if !response.ok() {
        let text = response.text().await.unwrap_or_default();
        return Err(serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v["error"].as_str().map(String::from))
            .unwrap_or(text));
    }
    response.json().await.map_err(|e| e.to_string())
}
