use reqwest::{Client, Response, Url};
use std::{sync::LazyLock, time::Duration};

const MAX_BYTES: usize = 2 * 1024 * 1024;

static CLIENT: LazyLock<Result<Client, String>> = LazyLock::new(|| {
  Client::builder()
    .https_only(true)
    .referer(false)
    .timeout(Duration::from_secs(15))
    .build()
    .map_err(request_error)
});

#[tauri::command]
pub async fn fetch_holiday_calendar(url: String) -> Result<String, String> {
  let url = Url::parse(&url).map_err(|_| "订阅地址无效")?;
  if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
    return Err("请使用不含用户名和密码的 HTTPS 订阅地址".into());
  }

  let client = CLIENT.as_ref().map_err(Clone::clone)?;
  let response = client.get(url).send().await.map_err(request_error)?;
  read_calendar(response).await
}

fn request_error(error: reqwest::Error) -> String {
  // 订阅链接可能包含访问令牌，不能将 reqwest 的原始错误传到界面。
  if error.is_timeout() {
    "读取订阅超时，请稍后重试".into()
  } else {
    "无法读取订阅，请检查地址或网络连接".into()
  }
}

async fn read_calendar(mut response: Response) -> Result<String, String> {
  if !response.status().is_success() {
    return Err(format!("订阅源返回 HTTP {}", response.status().as_u16()));
  }
  let mut bytes = Vec::new();
  while let Some(chunk) = response.chunk().await.map_err(request_error)? {
    if bytes.len() + chunk.len() > MAX_BYTES {
      return Err("订阅文件超过 2 MiB".into());
    }
    bytes.extend_from_slice(&chunk);
  }
  String::from_utf8(bytes).map_err(|_| "订阅文件需要使用 UTF-8 编码".into())
}

#[cfg(test)]
mod tests {
  use super::*;
  use tauri::async_runtime::block_on;

  #[test]
  fn rejects_non_https_and_credentials_without_echoing_the_url() {
    for url in ["http://example.org/?token=secret", "https://user:secret@example.org/"] {
      let error = block_on(fetch_holiday_calendar(url.into())).unwrap_err();
      assert!(!error.contains("secret"));
    }
  }

  #[test]
  fn checks_status_utf8_and_actual_body_size_without_content_length() {
    let read = |status: u16, bytes: Vec<u8>| {
      let response = tauri::http::Response::builder().status(status).body(bytes).unwrap();
      block_on(read_calendar(response.into()))
    };
    assert_eq!(read(200, vec![b'a'; MAX_BYTES]).unwrap().len(), MAX_BYTES);
    assert!(read(200, vec![b'a'; MAX_BYTES + 1]).unwrap_err().contains("2 MiB"));
    assert!(read(200, vec![0xff]).unwrap_err().contains("UTF-8"));
    assert!(read(404, vec![]).unwrap_err().contains("404"));
  }
}
