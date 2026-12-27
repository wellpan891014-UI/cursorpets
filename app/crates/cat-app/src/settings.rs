//! 设置工作台：只绑 127.0.0.1 的极简 HTTP 服务，浏览器打开本地页面改设置。
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use crossbeam_channel::Sender;

#[derive(Debug, Clone)]
pub struct SettingsState {
    pub show: bool,
    pub companion: bool,
    pub typing_hide: bool,
    pub fullscreen_hide: bool,
    pub sound: bool,
    pub volume: u32,
    pub volume_meow: bool,
    pub scale: u32,
    pub coat: String,
    pub dot: bool,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            show: true,
            companion: false,
            typing_hide: true,
            fullscreen_hide: true,
            sound: true,
            volume: 60,
            volume_meow: true,
            scale: 100,
            coat: "black".to_string(),
            dot: false,
        }
    }
}

impl SettingsState {
    fn to_json(&self) -> String {
        format!(
            "{{\"show\":{},\"companion\":{},\"typing_hide\":{},\"fullscreen_hide\":{},\"sound\":{},\"volume\":{},\"volume_meow\":{},\"scale\":{},\"coat\":\"{}\",\"dot\":{}}}",
            self.show,
            self.companion,
            self.typing_hide,
            self.fullscreen_hide,
            self.sound,
            self.volume,
            self.volume_meow,
            self.scale,
            self.coat,
            self.dot
        )
    }
}

/// (key, value) 命令，发给主线程应用。
pub type SettingsCommand = (String, String);

const HTML: &str = include_str!("../assets/settings/settings.html");

fn image(name: &str) -> Option<(&'static [u8], &'static str)> {
    macro_rules! img {
        ($file:literal, $mime:literal) => {
            (include_bytes!(concat!("../assets/settings/", $file)).as_slice(), $mime)
        };
    }
    Some(match name {
        "idle_08.png" => img!("idle_08.png", "image/png"),
        "coat_black.png" => img!("coat_black.png", "image/png"),
        "coat_orange.png" => img!("coat_orange.png", "image/png"),
        "coat_tuxedo.png" => img!("coat_tuxedo.png", "image/png"),
        "coat_calico.png" => img!("coat_calico.png", "image/png"),
        "coat_siamese.png" => img!("coat_siamese.png", "image/png"),
        "coat_white.png" => img!("coat_white.png", "image/png"),
        "coat_mainecoon.png" => img!("coat_mainecoon.png", "image/png"),
        "anim_feed.gif" => img!("anim_feed.gif", "image/gif"),
        "anim_paw_both.gif" => img!("anim_paw_both.gif", "image/gif"),
        "anim_roll.gif" => img!("anim_roll.gif", "image/gif"),
        "anim_stretch.gif" => img!("anim_stretch.gif", "image/gif"),
        "anim_sleep.gif" => img!("anim_sleep.gif", "image/gif"),
        "anim_idle.gif" => img!("anim_idle.gif", "image/gif"),
        _ => return None,
    })
}

fn respond(stream: &mut std::net::TcpStream, status: &str, mime: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

fn query_param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then_some(v)
    })
}

/// 启动服务线程，返回实际监听端口；全部被占用返回 None。
pub fn spawn(
    state: Arc<Mutex<SettingsState>>,
    tx: Sender<SettingsCommand>,
) -> Option<u16> {
    let mut listener = None;
    for port in 17890..=17899u16 {
        if let Ok(l) = TcpListener::bind(("127.0.0.1", port)) {
            listener = Some((l, port));
            break;
        }
    }
    let (listener, port) = listener?;
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let state = Arc::clone(&state);
            let tx = tx.clone();
            std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/")
                    .to_string();
                let (route, query) = match path.split_once('?') {
                    Some((r, q)) => (r.to_string(), q.to_string()),
                    None => (path, String::new()),
                };
                match route.as_str() {
                    "/" | "/index.html" => {
                        respond(&mut stream, "200 OK", "text/html; charset=utf-8", HTML.as_bytes())
                    }
                    "/state" => {
                        let json = state.lock().map(|s| s.to_json()).unwrap_or_default();
                        respond(&mut stream, "200 OK", "application/json", json.as_bytes());
                    }
                    "/set" => {
                        if let (Some(k), Some(v)) =
                            (query_param(&query, "k"), query_param(&query, "v"))
                        {
                            let _ = tx.send((k.to_string(), v.to_string()));
                        }
                        respond(&mut stream, "200 OK", "text/plain", b"ok");
                    }
                    _ if route.starts_with("/img/") => {
                        match image(&route["/img/".len()..]) {
                            Some((bytes, mime)) => respond(&mut stream, "200 OK", mime, bytes),
                            None => respond(&mut stream, "404 Not Found", "text/plain", b"404"),
                        }
                    }
                    _ => respond(&mut stream, "404 Not Found", "text/plain", b"404"),
                }
            });
        }
    });
    Some(port)
}

/// 用系统默认浏览器打开设置页（不弹窗控制台）。
pub fn open_browser(port: u16) {
    let url = format!("http://127.0.0.1:{port}/");
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!("Start-Process '{url}'"),
            ])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(&url).spawn();
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn serves_page_state_and_set() {
        let state = Arc::new(Mutex::new(SettingsState::default()));
        let (tx, rx) = crossbeam_channel::unbounded();
        let port = spawn(state, tx).expect("port");
        let get = |path: &str| {
            let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(s, "GET {path} HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        };
        assert!(get("/").contains("选你的猫"));
        assert!(get("/state").contains("\"coat\":\"black\""));
        assert!(get("/set?k=sound&v=0").contains("ok"));
        assert_eq!(rx.recv().unwrap(), ("sound".to_string(), "0".to_string()));
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET /img/coat_black.png HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
        let mut buf = Vec::new();
        s.read_to_end(&mut buf).unwrap();
        assert!(buf.windows(4).any(|w| w == b"\x89PNG"));
    }
}
