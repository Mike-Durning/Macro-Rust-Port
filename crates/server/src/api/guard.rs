use axum::{
    extract::Request,
    http::{Method, StatusCode},
    middleware::Next,
    response::Response,
};

pub async fn local_request(request: Request, next: Next) -> Result<Response, StatusCode> {
    let host = request.headers().get("host").and_then(|v| v.to_str().ok());
    if host != Some("127.0.0.1:3401") {
        return Err(StatusCode::FORBIDDEN);
    }
    if let Some(origin) = request.headers().get("origin")
        && origin != "http://127.0.0.1:3401"
    {
        return Err(StatusCode::FORBIDDEN);
    }
    if request
        .headers()
        .get("sec-fetch-site")
        .is_some_and(|s| s == "cross-site")
    {
        return Err(StatusCode::FORBIDDEN);
    }
    if request.method() != Method::GET && request.method() != Method::HEAD {
        if request.method() != Method::POST
            || request
                .headers()
                .get("x-macropad-request")
                .is_none_or(|v| v != "1")
        {
            return Err(StatusCode::FORBIDDEN);
        }
        if request
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .is_none_or(|v| !v.starts_with("application/json"))
        {
            return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
        }
    }
    Ok(next.run(request).await)
}
