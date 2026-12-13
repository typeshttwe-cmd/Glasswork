//! HTTPS GET through Windows.Web.Http (uses the system TLS stack and proxy
//! settings; no extra HTTP library in the binary).

use crate::{hstr, Ctx, Res};
use windows::Foundation::Uri;
use windows::Web::Http::HttpClient;

pub fn get_string(url: &str) -> Res<String> {
    let client = HttpClient::new().ctx("http client")?;
    let uri = Uri::CreateUri(&hstr(url)).ctx("url")?;
    let resp = client
        .GetAsync(&uri)
        .ctx("request")?
        .join()
        .ctx("request")?;
    let status = resp.StatusCode().ctx("status")?.0;
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {status}"));
    }
    let body = resp
        .Content()
        .ctx("body")?
        .ReadAsStringAsync()
        .ctx("body")?
        .join()
        .ctx("body")?;
    Ok(body.to_string())
}
