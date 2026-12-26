use std::io::{Read, Write};
use std::net::TcpListener;

use harbourlight_app::favicon::{
    FaviconError, IconFormat, default_app_icon, detect_icon_format, extract_icon_candidates,
    fetch_site_favicon,
};
use url::Url;

const PNG_HEADER: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";

#[test]
fn detects_icon_formats_from_magic_bytes() {
    assert_eq!(detect_icon_format(PNG_HEADER), Some(IconFormat::Png));
    assert_eq!(detect_icon_format(&[0x00, 0x00, 0x01, 0x00, 0x01, 0x00]),
               Some(IconFormat::Ico));
    assert_eq!(detect_icon_format(b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>"),
               Some(IconFormat::Svg));
    assert_eq!(detect_icon_format(b"<?xml version=\"1.0\"?><svg/>"),
               Some(IconFormat::Svg));
    assert_eq!(detect_icon_format(b"<html>not an icon</html>"), None);
    assert_eq!(detect_icon_format(b""), None);
}

#[test]
fn extracts_and_ranks_candidates_and_blocks_downgrades() {
    let base = Url::parse("https://app.example.com/inbox").unwrap();
    let html = r#"
      <html><head>
        <link rel="icon" href="/favicon.ico">
        <link rel="icon" type="image/png" sizes="32x32" href="/icon-32.png">
        <link rel="apple-touch-icon" sizes="180x180" href="/apple-180.png">
        <link rel="icon" href="http://insecure.example.com/icon.png">
        <link rel="icon" href="data:image/png;base64,aaaa">
        <link rel="stylesheet" href="/style.css">
      </head><body>
        <link rel="apple-touch-icon" href="/ignored-body.png">
      </body></html>
    "#;

    let candidates = extract_icon_candidates(html, &base);
    let urls: Vec<&str> = candidates.iter().map(Url::as_str).collect();
    assert_eq!(urls[0], "https://app.example.com/apple-180.png");
    assert_eq!(urls[1], "https://app.example.com/icon-32.png");
    assert!(urls.contains(&"https://app.example.com/favicon.ico"));
    assert!(!urls.iter().any(|u| u.starts_with("http://")));
    assert!(!urls.iter().any(|u| u.starts_with("data:")));
    assert!(!urls.iter().any(|u| u.contains("ignored-body")));
}

#[test]
fn rejects_non_http_schemes() {
    let url = Url::parse("file:///etc/passwd").unwrap();
    assert!(matches!(fetch_site_favicon(&url),
                     Err(FaviconError::UnsupportedScheme)));
}

#[test]
fn fetches_favicon_from_local_server_and_cleans_up_temp_file() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let html = r#"<html><head><link rel="apple-touch-icon" href="/touch.png"></head></html>"#;

    let handle = std::thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            if req.starts_with("GET /touch.png ") {
                let header = format!("HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                     PNG_HEADER.len());
                stream.write_all(header.as_bytes()).unwrap();
                stream.write_all(PNG_HEADER).unwrap();
            }
            else {
                let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                   html.len(),
                                   html);
                stream.write_all(resp.as_bytes()).unwrap();
            }
        }
    });

    let site_url = Url::parse(&format!("http://{addr}/")).unwrap();
    let result = fetch_site_favicon(&site_url);
    handle.join().unwrap();

    if cfg!(any(target_os = "macos", target_os = "linux")) {
        let icon = result.unwrap();
        let saved_path = icon.path().to_path_buf();
        assert!(saved_path.is_file());
        assert_eq!(saved_path.extension().and_then(|e| e.to_str()), Some("png"));
        drop(icon);
        assert!(!saved_path.exists(),
                "temp icon file must be removed on drop");
    }
    else {
        assert!(matches!(result, Err(FaviconError::NotFound(_))));
    }
}

#[test]
fn default_app_icon_writes_host_format_and_cleans_up_on_drop() {
    let icon = default_app_icon().unwrap();
    let path = icon.path().to_path_buf();
    assert!(path.is_file());
    let expected_ext = if cfg!(target_os = "macos") {
        "icns"
    }
    else if cfg!(target_os = "windows") {
        "ico"
    }
    else {
        "png"
    };
    assert_eq!(path.extension().and_then(|e| e.to_str()),
               Some(expected_ext));
    let bytes = std::fs::read(&path).unwrap();
    assert!(!bytes.is_empty());
    drop(icon);
    assert!(!path.exists(),
            "temp default icon file must be removed on drop");
}
