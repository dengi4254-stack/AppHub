//! Транспорт HTTP: тонкая абстракция над `reqwest`, чтобы движок загрузки
//! можно было тестировать на фиктивных ответах без сети.
//!
//! Перенаправления не выполняются клиентом (`Policy::none()`): движок сам
//! проверяет каждый шаг редиректа по белого списку доменов.

use bytes::Bytes;
use futures_util::stream::BoxStream;
use futures_util::{FutureExt, StreamExt};
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

pub type ByteStream = BoxStream<'static, Result<Bytes, String>>;

/// Потоковый ответ HTTP. Для редиректов важен только `status`/`location`.
pub struct HttpResponse {
    pub status: u16,
    pub location: Option<String>,
    pub content_length: Option<u64>,
    pub body: ByteStream,
}

/// Абстракция HTTP-клиента.
pub trait Transport: Send + Sync {
    fn get<'a>(
        &'a self,
        url: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<HttpResponse, String>> + Send + 'a>>;
}

/// Настоящий HTTP-клиент на `reqwest` (HTTPS only, системный TLS Windows).
pub struct ReqwestTransport {
    client: reqwest::Client,
}

impl ReqwestTransport {
    pub fn new() -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .https_only(true)
            .connect_timeout(Duration::from_secs(15))
            .user_agent(format!("AppHub/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|error| format!("Не удалось создать HTTP-клиент: {error}"))?;
        Ok(Self { client })
    }
}

impl Transport for ReqwestTransport {
    fn get<'a>(
        &'a self,
        url: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<HttpResponse, String>> + Send + 'a>> {
        async move {
            let response = self
                .client
                .get(url)
                .send()
                .await
                .map_err(|error| format!("Сетевая ошибка: {}", request_error_text(&error)))?;
            let status = response.status().as_u16();
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string);
            let content_length = response
                .headers()
                .get(reqwest::header::CONTENT_LENGTH)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.trim().parse::<u64>().ok());
            let body = response
                .bytes_stream()
                .map(|item| {
                    item.map_err(|error| format!("Ошибка чтения ответа: {}", request_error_text(&error)))
                })
                .boxed();
            Ok(HttpResponse {
                status,
                location,
                content_length,
                body,
            })
        }
        .boxed()
    }
}

/// Текст ошибки `reqwest` без URL (в URL могут быть токены и параметры).
fn request_error_text(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        return "превышено время ожидания".to_string();
    }
    if error.is_connect() {
        return "не удалось установить соединение".to_string();
    }
    if error.is_body() || error.is_decode() {
        return "обрыв соединения при передаче данных".to_string();
    }
    let mut text = error.to_string();
    if let Some(position) = text.find(" for url") {
        text.truncate(position);
    }
    if text.chars().count() > 200 {
        text = text.chars().take(200).collect();
    }
    text
}
