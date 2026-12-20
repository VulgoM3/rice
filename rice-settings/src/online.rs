//! Busca e download de wallpapers online (Wallhaven e Openverse) usando `curl`.
//!
//! - Busca: thread por requisição (o `App` descarta respostas antigas por `req_id`).
//! - Miniaturas: pool de workers com cache em disco (`~/.cache/rice-settings/online-thumbs`).
//! - Downloads: pool de workers que baixam para um arquivo temporário oculto,
//!   validam a imagem e renomeiam atomicamente para a pasta de wallpapers.

use crate::backend::ThumbImage;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

const UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36";
pub const ONLINE_THUMB_W: u32 = 480;
pub const ONLINE_THUMB_H: u32 = 270;
const OPENVERSE_PAGE_SIZE: u32 = 24;

// ---------------------------------------------------------------------------
// Tipos públicos
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnlineSource {
    Wallhaven,
    Openverse,
}

impl OnlineSource {
    pub const ALL: [OnlineSource; 2] = [OnlineSource::Wallhaven, OnlineSource::Openverse];

    pub fn label(self) -> &'static str {
        match self {
            OnlineSource::Wallhaven => "Wallhaven",
            OnlineSource::Openverse => "Openverse",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            OnlineSource::Wallhaven => "wallhaven",
            OnlineSource::Openverse => "openverse",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            OnlineSource::Wallhaven => "wallhaven.cc · wallpapers em alta resolução (uso pessoal)",
            OnlineSource::Openverse => "openverse.org · imagens Creative Commons (créditos ao autor)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnlineSort {
    Relevance,
    Top,
    Recent,
}

impl OnlineSort {
    pub const ALL: [OnlineSort; 3] = [
        OnlineSort::Relevance,
        OnlineSort::Top,
        OnlineSort::Recent,
    ];

    pub fn label(self) -> &'static str {
        match self {
            OnlineSort::Relevance => "Relevância",
            OnlineSort::Top => "Mais vistos",
            OnlineSort::Recent => "Recentes",
        }
    }
}

/// Filtros de resolução mínima (largura x altura).
pub const RESOLUTIONS: [(&str, Option<(u32, u32)>); 4] = [
    ("Qualquer", None),
    ("1080p", Some((1920, 1080))),
    ("1440p", Some((2560, 1440))),
    ("4K", Some((3840, 2160))),
];

#[derive(Clone, Debug)]
pub struct OnlineItem {
    pub source: OnlineSource,
    pub id: String,
    pub title: String,
    pub author: String,
    pub width: u32,
    pub height: u32,
    pub file_size: Option<u64>,
    pub file_type: Option<String>,
    /// Página do wallpaper no site de origem.
    pub page_url: String,
    /// URL do arquivo original.
    pub full_url: String,
    /// URL da miniatura (pode falhar; ver `thumb_urls`).
    pub thumb_url: String,
    /// Alternativa de miniatura (ex.: Special:Redirect da Wikimedia).
    pub thumb_fallback_url: Option<String>,
    pub license: Option<String>,
}

impl OnlineItem {
    /// Chave estável do item (fonte + id).
    pub fn key(&self) -> String {
        format!("{}:{}", self.source.id(), self.id)
    }

    pub fn ext(&self) -> &'static str {
        if let Some(ft) = &self.file_type {
            let lower = ft.to_ascii_lowercase();
            if lower.contains("png") {
                return "png";
            }
            if lower.contains("webp") {
                return "webp";
            }
            if lower.contains("gif") {
                return "gif";
            }
            if lower.contains("jpeg") || lower.contains("jpg") {
                return "jpg";
            }
        }
        let path = self.full_url.split(['?', '#']).next().unwrap_or("");
        let ext = path
            .rsplit('.')
            .next()
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        match ext.as_str() {
            "png" => "png",
            "webp" => "webp",
            "gif" => "gif",
            _ => "jpg",
        }
    }

    /// URLs candidatas de miniatura, em ordem de preferência.
    pub fn thumb_urls(&self) -> Vec<String> {
        let mut out = Vec::new();
        if !self.thumb_url.is_empty() {
            out.push(self.thumb_url.clone());
        }
        if let Some(fb) = &self.thumb_fallback_url {
            if !fb.is_empty() && !out.contains(fb) {
                out.push(fb.clone());
            }
        }
        if !self.full_url.is_empty() && !out.contains(&self.full_url) {
            out.push(self.full_url.clone());
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct SearchQuery {
    pub source: OnlineSource,
    pub query: String,
    pub sort: OnlineSort,
    /// Largura/altura mínimas (None = qualquer).
    pub min_resolution: Option<(u32, u32)>,
    pub page: u32,
}

#[derive(Clone, Debug)]
pub struct SearchPage {
    pub items: Vec<OnlineItem>,
    pub page: u32,
    pub last_page: u32,
    pub total: u32,
}

pub enum OnlineEvent {
    SearchDone {
        req_id: u64,
        result: Result<SearchPage, String>,
    },
    ThumbDone {
        key: String,
        result: Result<ThumbImage, String>,
    },
    DownloadDone {
        key: String,
        title: String,
        apply: bool,
        result: Result<PathBuf, String>,
    },
}

// ---------------------------------------------------------------------------
// URL helpers
// ---------------------------------------------------------------------------

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn build_url(base: &str, params: &[(&str, String)]) -> String {
    let mut url = String::from(base);
    for (i, (k, v)) in params.iter().enumerate() {
        url.push(if i == 0 { '?' } else { '&' });
        url.push_str(k);
        url.push('=');
        url.push_str(&url_encode(v));
    }
    url
}

// ---------------------------------------------------------------------------
// curl
// ---------------------------------------------------------------------------

/// Executa `curl` e retorna o corpo (texto) e o código HTTP.
fn curl_text(url: &str, timeout_secs: u32) -> Result<String, String> {
    let out = Command::new("curl")
        .args([
            "-sS",
            "-L",
            "--connect-timeout",
            "10",
            "--max-time",
            &timeout_secs.to_string(),
            "-A",
            UA,
            "-H",
            "Accept: application/json,text/plain,*/*",
            "-w",
            "\n%{http_code}",
            url,
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("falha ao executar curl: {}", e))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let msg = err
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("curl falhou");
        return Err(format!("sem conexão ({})", msg));
    }
    let body = String::from_utf8_lossy(&out.stdout).to_string();
    let Some((json, code)) = body.rsplit_once('\n') else {
        return Err("resposta vazia do servidor".to_string());
    };
    let code = code.trim();
    if code != "200" {
        // Tenta extrair uma mensagem de erro do JSON de resposta.
        let detail = serde_json::from_str::<Value>(json)
            .ok()
            .and_then(|v| {
                v.get("error")
                    .and_then(|e| {
                        e.as_str().map(|s| s.to_string()).or_else(|| {
                            e.get("detail").and_then(|d| d.as_str()).map(|s| s.to_string())
                        })
                    })
                    .or_else(|| v.get("detail").and_then(|d| d.as_str()).map(|s| s.to_string()))
            })
            .unwrap_or_else(|| format!("HTTP {}", code));
        return Err(detail);
    }
    Ok(json.to_string())
}

/// Baixa `url` para `dest`. Retorna (content_type, tamanho).
fn curl_download(url: &str, dest: &Path, timeout_secs: u32) -> Result<(String, u64), String> {
    if let Some(parent) = dest.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let out = Command::new("curl")
        .args([
            "-sS",
            "-L",
            "--connect-timeout",
            "10",
            "--max-time",
            &timeout_secs.to_string(),
            "-A",
            UA,
            "-o",
        ])
        .arg(dest)
        .arg("-w")
        .arg("%{http_code} %{content_type} %{size_download}")
        .arg(url)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("falha ao executar curl: {}", e))?;
    if !out.status.success() {
        let _ = fs::remove_file(dest);
        let err = String::from_utf8_lossy(&out.stderr);
        let msg = err
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("curl falhou");
        return Err(format!("sem conexão ({})", msg));
    }
    let meta = String::from_utf8_lossy(&out.stdout);
    let mut parts = meta.split_whitespace();
    let code = parts.next().unwrap_or("000");
    let ctype = parts.next().unwrap_or("").to_ascii_lowercase();
    let size = parts
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    if code != "200" {
        let _ = fs::remove_file(dest);
        return Err(format!("HTTP {}", code));
    }
    if size == 0 {
        let _ = fs::remove_file(dest);
        return Err("arquivo vazio".to_string());
    }
    Ok((ctype, size))
}

// ---------------------------------------------------------------------------
// Parsing das APIs
// ---------------------------------------------------------------------------

fn clean_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for c in raw.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    let out = out
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&nbsp;", " ");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn as_u32(v: &Value, key: &str) -> Option<u32> {
    v.get(key).and_then(|x| x.as_u64()).map(|n| n.min(u32::MAX as u64) as u32)
}

fn as_u64(v: &Value, key: &str) -> Option<u64> {
    v.get(key).and_then(|x| x.as_u64())
}

fn parse_wallhaven(body: &str, q: &SearchQuery) -> Result<SearchPage, String> {
    let root: Value =
        serde_json::from_str(body).map_err(|_| "resposta inválida do Wallhaven".to_string())?;
    if let Some(err) = root.get("error").and_then(|e| e.as_str()) {
        return Err(format!("Wallhaven: {}", err));
    }
    let data = root
        .get("data")
        .and_then(|d| d.as_array())
        .ok_or_else(|| "resposta do Wallhaven sem resultados".to_string())?;
    let mut items = Vec::new();
    for it in data {
        let Some(id) = it.get("id").and_then(|x| x.as_str()) else {
            continue;
        };
        let full_url = it
            .get("path")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let width = as_u32(it, "dimension_x").unwrap_or(0);
        let height = as_u32(it, "dimension_y").unwrap_or(0);
        if let Some((mw, mh)) = q.min_resolution {
            if width < mw || height < mh {
                continue;
            }
        }
        let thumbs = it.get("thumbs");
        let thumb_url = thumbs
            .and_then(|t| t.get("large"))
            .and_then(|x| x.as_str())
            .or_else(|| thumbs.and_then(|t| t.get("original")).and_then(|x| x.as_str()))
            .unwrap_or("")
            .to_string();
        let page_url = it
            .get("url")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let category = it
            .get("category")
            .and_then(|x| x.as_str())
            .unwrap_or("general");
        let category_label = match category {
            "people" => "pessoas",
            "anime" => "anime",
            _ => "geral",
        };
        items.push(OnlineItem {
            source: OnlineSource::Wallhaven,
            id: id.to_string(),
            title: format!("Wallhaven #{}", id),
            author: format!("wallhaven.cc · {}", category_label),
            width,
            height,
            file_size: as_u64(it, "file_size"),
            file_type: it
                .get("file_type")
                .and_then(|x| x.as_str())
                .map(String::from),
            page_url,
            full_url,
            thumb_url,
            thumb_fallback_url: None,
            license: None,
        });
    }
    let meta = root.get("meta");
    let page = meta
        .and_then(|m| as_u32(m, "current_page"))
        .unwrap_or(q.page);
    let last_page = meta
        .and_then(|m| as_u32(m, "last_page"))
        .unwrap_or(page)
        .max(page);
    let total = meta.and_then(|m| as_u32(m, "total")).unwrap_or(items.len() as u32);
    Ok(SearchPage {
        items,
        page,
        last_page,
        total,
    })
}

/// Miniatura da Wikimedia via Special:Redirect (o endpoint /thumb/ da Openverse
/// costuma responder HTTP 424 para itens da Wikimedia).
fn wikimedia_fallback(url: &str) -> Option<String> {
    let without_q = url.split(['?', '#']).next().unwrap_or(url);
    if !without_q.contains("/wikipedia/commons/") {
        return None;
    }
    let file = without_q.rsplit('/').next()?;
    if file.is_empty() {
        return None;
    }
    Some(format!(
        "https://commons.wikimedia.org/wiki/Special:Redirect/file/{}?width=500",
        file
    ))
}

fn allowed_image_url(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or("");
    let lower = path.to_ascii_lowercase();
    [".jpg", ".jpeg", ".png", ".webp", ".gif"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

fn parse_openverse(body: &str, q: &SearchQuery) -> Result<SearchPage, String> {
    let root: Value =
        serde_json::from_str(body).map_err(|_| "resposta inválida do Openverse".to_string())?;
    if let Some(detail) = root.get("detail").and_then(|e| e.as_str()) {
        return Err(format!("Openverse: {}", detail));
    }
    let results = root
        .get("results")
        .and_then(|d| d.as_array())
        .ok_or_else(|| "resposta do Openverse sem resultados".to_string())?;
    let mut items = Vec::new();
    for it in results {
        let Some(id) = it.get("id").and_then(|x| x.as_str()) else {
            continue;
        };
        let full_url = it
            .get("url")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if full_url.is_empty() || !allowed_image_url(&full_url) {
            continue;
        }
        let width = as_u32(it, "width").unwrap_or(0);
        let height = as_u32(it, "height").unwrap_or(0);
        if width == 0 || height == 0 {
            continue;
        }
        if width < height {
            continue;
        }
        if let Some((mw, mh)) = q.min_resolution {
            if width < mw || height < mh {
                continue;
            }
        }
        let raw_title = it.get("title").and_then(|x| x.as_str()).unwrap_or("");
        let mut title = clean_text(raw_title);
        if title.is_empty() {
            let short: String = id.chars().take(8).collect();
            title = format!("Openverse {}", short);
        }
        let creator = it
            .get("creator")
            .and_then(|x| x.as_str())
            .map(clean_text)
            .unwrap_or_default();
        let provider = it
            .get("provider")
            .and_then(|x| x.as_str())
            .or_else(|| it.get("source").and_then(|x| x.as_str()))
            .unwrap_or("Openverse")
            .to_string();
        let author = if creator.is_empty() {
            provider
        } else {
            format!("{} ({})", creator, provider)
        };
        let license = it
            .get("license")
            .and_then(|x| x.as_str())
            .map(|l| {
                let version = it
                    .get("license_version")
                    .and_then(|x| x.as_str())
                    .unwrap_or("");
                let upper = l.to_ascii_uppercase();
                if version.is_empty() {
                    upper
                } else {
                    format!("{} {}", upper, version)
                }
            });
        let thumbnail = it
            .get("thumbnail")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let fallback = wikimedia_fallback(&full_url);
        let thumb_url = if thumbnail.is_empty() {
            fallback.clone().unwrap_or_default()
        } else {
            thumbnail
        };
        let thumb_fallback_url = if thumb_url == fallback.clone().unwrap_or_default() {
            None
        } else {
            fallback
        };
        let page_url = it
            .get("foreign_landing_url")
            .and_then(|x| x.as_str())
            .or_else(|| it.get("detail_url").and_then(|x| x.as_str()))
            .unwrap_or("")
            .to_string();
        let file_type = it
            .get("filetype")
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .map(String::from);
        items.push(OnlineItem {
            source: OnlineSource::Openverse,
            id: id.to_string(),
            title,
            author,
            width,
            height,
            file_size: as_u64(it, "filesize"),
            file_type,
            page_url,
            full_url,
            thumb_url,
            thumb_fallback_url,
            license,
        });
    }
    let page = as_u32(&root, "page").unwrap_or(q.page).max(1);
    let last_page = as_u32(&root, "page_count").unwrap_or(page).max(page);
    let total = as_u32(&root, "result_count").unwrap_or(items.len() as u32);
    Ok(SearchPage {
        items,
        page,
        last_page,
        total,
    })
}

pub fn run_search(q: &SearchQuery) -> Result<SearchPage, String> {
    let query = q.query.trim();
    match q.source {
        OnlineSource::Wallhaven => {
            let sorting = match q.sort {
                OnlineSort::Relevance => {
                    if query.is_empty() {
                        "views"
                    } else {
                        "relevance"
                    }
                }
                OnlineSort::Top => "views",
                OnlineSort::Recent => "date_added",
            };
            let mut params: Vec<(&str, String)> = vec![
                ("categories", "111".to_string()),
                ("purity", "100".to_string()),
                ("sorting", sorting.to_string()),
                ("order", "desc".to_string()),
                ("page", q.page.max(1).to_string()),
            ];
            if !query.is_empty() {
                params.push(("q", query.to_string()));
            }
            if let Some((w, h)) = q.min_resolution {
                params.push(("atleast", format!("{}x{}", w, h)));
            }
            let url = build_url("https://wallhaven.cc/api/v1/search", &params);
            let body = curl_text(&url, 25).map_err(|e| format!("Wallhaven: {}", e))?;
            parse_wallhaven(&body, q)
        }
        OnlineSource::Openverse => {
            let ordering = match q.sort {
                OnlineSort::Recent => "created_on",
                _ => "relevance",
            };
            let mut params: Vec<(&str, String)> = vec![
                ("page_size", OPENVERSE_PAGE_SIZE.to_string()),
                ("page", q.page.max(1).to_string()),
                ("aspect_ratio", "wide".to_string()),
                ("size", "large".to_string()),
                ("ordering", ordering.to_string()),
            ];
            if !query.is_empty() {
                params.push(("q", query.to_string()));
            }
            let url = build_url("https://api.openverse.org/v1/images/", &params);
            let body = curl_text(&url, 25).map_err(|e| {
                let lower = e.to_ascii_lowercase();
                if lower.contains("throttled") || lower.contains("429") {
                    "Openverse: limite de buscas anônimas atingido pelo servidor. Tente novamente mais tarde ou use o Wallhaven.".to_string()
                } else {
                    format!("Openverse: {}", e)
                }
            })?;
            parse_openverse(&body, q)
        }
    }
}

// ---------------------------------------------------------------------------
// Pool de workers online
// ---------------------------------------------------------------------------

struct ThumbJob {
    key: String,
    urls: Vec<String>,
    cache_file: PathBuf,
}

pub struct DownloadJob {
    pub key: String,
    pub title: String,
    pub author: String,
    pub source: OnlineSource,
    pub id: String,
    pub url: String,
    pub ext: &'static str,
    pub dest_dir: PathBuf,
    pub apply: bool,
}

struct DownloadResult {
    key: String,
    title: String,
    apply: bool,
    result: Result<PathBuf, String>,
}

pub struct OnlinePool {
    event_rx: Receiver<OnlineEvent>,
    event_tx: Sender<OnlineEvent>,
    thumb_tx: Sender<ThumbJob>,
    dl_tx: Sender<DownloadJob>,
    thumbs_dir: PathBuf,
}

impl OnlinePool {
    pub fn new(thumbs_dir: PathBuf) -> Self {
        let (event_tx, event_rx) = mpsc::channel::<OnlineEvent>();
        let (thumb_tx, thumb_rx) = mpsc::channel::<ThumbJob>();
        let (dl_tx, dl_rx) = mpsc::channel::<DownloadJob>();
        let (dl_res_tx, dl_res_rx) = mpsc::channel::<DownloadResult>();

        // Miniaturas: 3 workers
        let shared_rx = Arc::new(Mutex::new(thumb_rx));
        for i in 0..3 {
            let rx = Arc::clone(&shared_rx);
            let ev = event_tx.clone();
            let _ = thread::Builder::new()
                .name(format!("rice-online-thumb-{}", i))
                .spawn(move || loop {
                    let job = {
                        let Ok(guard) = rx.lock() else { break };
                        guard.recv()
                    };
                    let Ok(job) = job else { break };
                    let result = make_online_thumb(&job.urls, &job.cache_file);
                    if ev
                        .send(OnlineEvent::ThumbDone {
                            key: job.key,
                            result,
                        })
                        .is_err()
                    {
                        break;
                    }
                });
        }

        // Downloads: 2 workers
        let dl_shared = Arc::new(Mutex::new(dl_rx));
        for i in 0..2 {
            let rx = Arc::clone(&dl_shared);
            let tx = dl_res_tx.clone();
            let _ = thread::Builder::new()
                .name(format!("rice-online-dl-{}", i))
                .spawn(move || loop {
                    let job = {
                        let Ok(guard) = rx.lock() else { break };
                        guard.recv()
                    };
                    let Ok(job) = job else { break };
                    let key = job.key.clone();
                    let title = job.title.clone();
                    let apply = job.apply;
                    let result = do_download(&job);
                    if tx
                        .send(DownloadResult {
                            key,
                            title,
                            apply,
                            result,
                        })
                        .is_err()
                    {
                        break;
                    }
                });
        }

        // Encaminha resultados de download para o canal principal de eventos.
        let fwd_ev = event_tx.clone();
        let _ = thread::Builder::new()
            .name("rice-online-dl-fwd".to_string())
            .spawn(move || {
                while let Ok(r) = dl_res_rx.recv() {
                    if fwd_ev
                        .send(OnlineEvent::DownloadDone {
                            key: r.key,
                            title: r.title,
                            apply: r.apply,
                            result: r.result,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            });

        Self {
            event_rx,
            event_tx,
            thumb_tx,
            dl_tx,
            thumbs_dir,
        }
    }

    pub fn search(&self, req_id: u64, query: SearchQuery) {
        let tx = self.event_tx.clone();
        let _ = thread::Builder::new()
            .name("rice-online-search".to_string())
            .spawn(move || {
                let result = run_search(&query);
                let _ = tx.send(OnlineEvent::SearchDone { req_id, result });
            });
    }

    pub fn thumb(&self, key: String, urls: Vec<String>) {
        let cache_file = self.thumb_cache_file(&key, &urls);
        let _ = self.thumb_tx.send(ThumbJob {
            key,
            urls,
            cache_file,
        });
    }

    fn thumb_cache_file(&self, key: &str, urls: &[String]) -> PathBuf {
        let mut hash: u64 = 0xcbf29ce484222325;
        for b in format!("v1-{}x{}-{}", ONLINE_THUMB_W, ONLINE_THUMB_H, key).bytes() {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        for u in urls {
            for b in u.bytes() {
                hash ^= b as u64;
                hash = hash.wrapping_mul(0x100000001b3);
            }
        }
        self.thumbs_dir.join(format!("{:016x}.png", hash))
    }

    pub fn download(&self, job: DownloadJob) {
        let _ = self.dl_tx.send(job);
    }

    pub fn try_recv(&self) -> Option<OnlineEvent> {
        self.event_rx.try_recv().ok()
    }
}

// ---------------------------------------------------------------------------
// Miniaturas online
// ---------------------------------------------------------------------------

fn load_rgb_thumb(img: &image::DynamicImage) -> ThumbImage {
    let rgb = img.to_rgb8();
    ThumbImage {
        width: rgb.width() as usize,
        height: rgb.height() as usize,
        rgb: rgb.into_raw(),
    }
}

fn thumb_from_file(src: &Path, cache_file: &Path) -> Result<ThumbImage, String> {
    // O temporário tem extensão `.part`: detecta o formato pelo conteúdo.
    let img = image::ImageReader::open(src)
        .and_then(|r| r.with_guessed_format())
        .map_err(|e| format!("imagem inválida: {}", e))?
        .decode()
        .map_err(|e| format!("imagem inválida: {}", e))?;
    let (w, h) = (img.width().max(1), img.height().max(1));
    let target_ratio = ONLINE_THUMB_W as f32 / ONLINE_THUMB_H as f32;
    let src_ratio = w as f32 / h as f32;
    let (cw, ch) = if src_ratio > target_ratio {
        (((h as f32) * target_ratio).round() as u32, h)
    } else {
        (w, ((w as f32) / target_ratio).round() as u32)
    };
    let cw = cw.clamp(1, w);
    let ch = ch.clamp(1, h);
    let x = (w - cw) / 2;
    let y = (h - ch) / 2;
    let cropped = img.crop_imm(x, y, cw, ch);
    let resized = cropped.resize_exact(
        ONLINE_THUMB_W,
        ONLINE_THUMB_H,
        image::imageops::FilterType::Triangle,
    );
    let rgb = resized.to_rgb8();
    if let Some(parent) = cache_file.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = rgb.save(cache_file);
    Ok(load_rgb_thumb(&image::DynamicImage::ImageRgb8(rgb)))
}

fn make_online_thumb(urls: &[String], cache_file: &Path) -> Result<ThumbImage, String> {
    if cache_file.exists() {
        if let Ok(img) = image::open(cache_file) {
            if img.width() == ONLINE_THUMB_W && img.height() == ONLINE_THUMB_H {
                return Ok(load_rgb_thumb(&img));
            }
        }
        let _ = fs::remove_file(cache_file);
    }
    if urls.is_empty() {
        return Err("sem miniatura disponível".to_string());
    }
    let tmp_dir = cache_file.parent().unwrap_or_else(|| Path::new("/tmp"));
    let _ = fs::create_dir_all(tmp_dir);
    let mut last_err = String::from("não foi possível baixar a miniatura");
    for (i, url) in urls.iter().enumerate() {
        let tmp = tmp_dir.join(format!(
            ".thumb-{}-{}-{}.part",
            std::process::id(),
            i,
            thread_id_hash()
        ));
        match curl_download(url, &tmp, 20) {
            Ok((ctype, _size)) => {
                if !ctype.starts_with("image/") {
                    let _ = fs::remove_file(&tmp);
                    last_err = format!("resposta não é imagem ({})", ctype);
                    continue;
                }
                match thumb_from_file(&tmp, cache_file) {
                    Ok(thumb) => {
                        let _ = fs::remove_file(&tmp);
                        return Ok(thumb);
                    }
                    Err(e) => {
                        let _ = fs::remove_file(&tmp);
                        last_err = e;
                    }
                }
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                last_err = e;
            }
        }
    }
    Err(last_err)
}

fn thread_id_hash() -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    thread::current().id().hash(&mut h);
    h.finish()
}

// ---------------------------------------------------------------------------
// Downloads
// ---------------------------------------------------------------------------

fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true;
    for c in input.chars().flat_map(|c| c.to_lowercase()) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
        if out.len() >= 56 {
            break;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

fn unique_final_path(dest_dir: &Path, base: &str, ext: &str) -> Result<PathBuf, String> {
    for n in 1..=999u32 {
        let name = if n == 1 {
            format!("{}.{}", base, ext)
        } else {
            format!("{}-{}.{}", base, n, ext)
        };
        let path = dest_dir.join(name);
        if !path.exists() {
            return Ok(path);
        }
    }
    Err("não foi possível escolher um nome de arquivo livre".to_string())
}

fn do_download(job: &DownloadJob) -> Result<PathBuf, String> {
    fs::create_dir_all(&job.dest_dir)
        .map_err(|e| format!("não foi possível criar {}: {}", job.dest_dir.display(), e))?;
    let title_slug = slugify(&job.title);
    let id_slug = slugify(&job.id);
    let body = if title_slug.is_empty() || title_slug == job.source.id() {
        if id_slug.is_empty() {
            "wallpaper".to_string()
        } else {
            id_slug.chars().take(24).collect()
        }
    } else {
        title_slug
    };
    let prefix = format!("{}-", job.source.id());
    let base = if body.starts_with(&prefix) {
        body
    } else {
        format!("{}-{}", job.source.id(), body)
    };
    let tmp = job.dest_dir.join(format!(
        ".{}.part-{}-{}",
        base,
        std::process::id(),
        thread_id_hash()
    ));
    let (ctype, _size) = curl_download(&job.url, &tmp, 90)?;
    if !ctype.is_empty() && !ctype.starts_with("image/") && !ctype.starts_with("application/octet-stream") {
        let _ = fs::remove_file(&tmp);
        return Err(format!("o link não retornou uma imagem ({})", ctype));
    }
    let dims = image::ImageReader::open(&tmp)
        .and_then(|r| r.with_guessed_format())
        .map_err(|e| e.to_string())
        .and_then(|r| r.into_dimensions().map_err(|e| e.to_string()));
    if let Err(e) = dims {
        let _ = fs::remove_file(&tmp);
        return Err(format!("arquivo não é uma imagem suportada ({})", e));
    }
    // Escolhe o nome final só depois do download: dois downloads simultâneos
    // com o mesmo título não sobrescrevem um ao outro.
    let final_path = match unique_final_path(&job.dest_dir, &base, job.ext) {
        Ok(p) => p,
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
    };
    if let Err(e) = fs::rename(&tmp, &final_path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("falha ao salvar o arquivo: {}", e));
    }
    Ok(final_path)
}

// ---------------------------------------------------------------------------
// Testes de parsing
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_builds_urls() {
        assert_eq!(url_encode("cyber punk&a=b"), "cyber%20punk%26a%3Db");
        let url = build_url(
            "https://example.com/api",
            &[("q", "gato preto".into()), ("page", "2".into())],
        );
        assert_eq!(url, "https://example.com/api?q=gato%20preto&page=2");
    }

    #[test]
    fn cleans_html_titles() {
        assert_eq!(
            clean_text("<div class='fn'> Puck Bay   After Winter </div> &amp; cia"),
            "Puck Bay After Winter & cia"
        );
    }

    #[test]
    fn parses_wallhaven_json() {
        let body = r#"{
            "data": [
                {
                    "id": "abc123",
                    "url": "https://wallhaven.cc/w/abc123",
                    "dimension_x": 3840,
                    "dimension_y": 2160,
                    "resolution": "3840x2160",
                    "category": "general",
                    "file_size": 1234567,
                    "file_type": "image/png",
                    "path": "https://w.wallhaven.cc/full/ab/wallhaven-abc123.png",
                    "thumbs": {"large": "https://th.wallhaven.cc/lg/ab/abc123.jpg"}
                }
            ],
            "meta": {"current_page": 2, "last_page": 50, "per_page": 24, "total": 1199}
        }"#;
        let q = SearchQuery {
            source: OnlineSource::Wallhaven,
            query: "gato".into(),
            sort: OnlineSort::Relevance,
            min_resolution: Some((1920, 1080)),
            page: 2,
        };
        let page = parse_wallhaven(body, &q).unwrap();
        assert_eq!(page.page, 2);
        assert_eq!(page.last_page, 50);
        assert_eq!(page.total, 1199);
        assert_eq!(page.items.len(), 1);
        let it = &page.items[0];
        assert_eq!(it.id, "abc123");
        assert_eq!(it.key(), "wallhaven:abc123");
        assert_eq!(it.width, 3840);
        assert_eq!(it.height, 2160);
        assert_eq!(it.ext(), "png");
        assert_eq!(it.title, "Wallhaven #abc123");
        assert_eq!(it.full_url, "https://w.wallhaven.cc/full/ab/wallhaven-abc123.png");
        assert_eq!(it.thumb_url, "https://th.wallhaven.cc/lg/ab/abc123.jpg");
        assert_eq!(it.file_size, Some(1234567));
    }

    #[test]
    fn parses_openverse_json_with_wikimedia_fallback() {
        let body = r#"{
            "result_count": 42,
            "page_count": 7,
            "page": 1,
            "results": [
                {
                    "id": "0d1e2f3a-aaaa-bbbb-cccc-1234567890ab",
                    "title": "<div class='fn'>Puck Bay After Winter</div>",
                    "creator": "Jan Kowalski",
                    "provider": "wikimedia",
                    "source": "wikimedia",
                    "width": 3488,
                    "height": 2188,
                    "url": "https://upload.wikimedia.org/wikipedia/commons/5/58/Puck%20Bay.jpg",
                    "thumbnail": "https://api.openverse.org/v1/images/x/thumb/",
                    "foreign_landing_url": "https://commons.wikimedia.org/wiki/File:Puck_Bay.jpg",
                    "license": "by-sa",
                    "license_version": "4.0",
                    "filesize": 200000,
                    "filetype": "jpg"
                },
                {
                    "id": "svg-item",
                    "title": "vetor",
                    "width": 1000,
                    "height": 1000,
                    "url": "https://example.com/a.svg",
                    "thumbnail": "",
                    "filetype": "svg"
                }
            ]
        }"#;
        let q = SearchQuery {
            source: OnlineSource::Openverse,
            query: String::new(),
            sort: OnlineSort::Relevance,
            min_resolution: Some((1920, 1080)),
            page: 1,
        };
        let page = parse_openverse(body, &q).unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.last_page, 7);
        assert_eq!(page.total, 42);
        let it = &page.items[0];
        assert_eq!(it.title, "Puck Bay After Winter");
        assert_eq!(it.author, "Jan Kowalski (wikimedia)");
        assert_eq!(it.license.as_deref(), Some("BY-SA 4.0"));
        assert!(it
            .thumb_fallback_url
            .as_deref()
            .unwrap()
            .contains("commons.wikimedia.org/wiki/Special:Redirect/file/Puck%20Bay.jpg?width=500"));
        let urls = it.thumb_urls();
        assert_eq!(urls.len(), 3);
        assert!(urls[0].starts_with("https://api.openverse.org/"));
        assert!(urls[1].contains("Special:Redirect"));
        assert!(urls[2].starts_with("https://upload.wikimedia.org/"));
    }

    #[test]
    fn slugifies_names() {
        assert_eq!(slugify("Olá, Mundo! 2026"), "ol-mundo-2026");
        assert_eq!(slugify("  ---  "), "");
        assert_eq!(slugify("Wallhaven #abc123"), "wallhaven-abc123");
        assert!(slugify(&"a".repeat(100)).len() <= 56);
    }


    fn temp_test_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rice-online-{}-{}-{}",
            tag,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn spawn_http_server(body: Vec<u8>, content_type: &'static str) -> String {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 2048];
                let _ = stream.read(&mut buf);
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    content_type,
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(&body);
                let _ = stream.flush();
            }
        });
        format!("http://{}/image", addr)
    }

    #[test]
    fn downloads_and_validates_local_image_job() {
        let dir = temp_test_dir("dl");
        let mut png_bytes = Vec::new();
        let img = image::RgbImage::from_fn(32, 18, |x, y| {
            image::Rgb([(x * 7) as u8, (y * 11) as u8, 128])
        });
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut std::io::Cursor::new(&mut png_bytes), image::ImageFormat::Png)
            .unwrap();
        let dest = dir.join("Pictures");
        let job = |title: &str, url: String| DownloadJob {
            key: "wallhaven:abc".into(),
            title: title.into(),
            author: "wallhaven.cc".into(),
            source: OnlineSource::Wallhaven,
            id: "abc".into(),
            url,
            ext: "png",
            dest_dir: dest.clone(),
            apply: false,
        };
        let url1 = spawn_http_server(png_bytes.clone(), "image/png");
        let first = do_download(&job("Natureza Linda!", url1)).unwrap();
        assert_eq!(
            first.file_name().unwrap().to_string_lossy(),
            "wallhaven-natureza-linda.png"
        );
        assert!(first.exists());
        assert_eq!(image::image_dimensions(&first).unwrap(), (32, 18));
        let url2 = spawn_http_server(png_bytes.clone(), "image/png");
        let second = do_download(&job("Natureza Linda!", url2)).unwrap();
        assert_eq!(
            second.file_name().unwrap().to_string_lossy(),
            "wallhaven-natureza-linda-2.png"
        );
        // Arquivo inválido é rejeitado e não deixa temporário para trás.
        let url_bad = spawn_http_server(b"isto nao e uma imagem".to_vec(), "image/png");
        let err = do_download(&job("ruim", url_bad)).unwrap_err();
        assert!(err.contains("não é uma imagem suportada"), "{}", err);
        assert!(!dest.join("wallhaven-ruim.png").exists());
        let leftovers: Vec<_> = fs::read_dir(&dest)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                name.ends_with(".part") || name.contains(".part-")
            })
            .collect();
        assert!(leftovers.is_empty(), "{:?}", leftovers);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn builds_thumb_fallback_chain() {
        let item = OnlineItem {
            source: OnlineSource::Wallhaven,
            id: "abc".into(),
            title: "Wallhaven #abc".into(),
            author: "wallhaven.cc".into(),
            width: 1920,
            height: 1080,
            file_size: None,
            file_type: Some("image/jpeg".into()),
            page_url: "https://wallhaven.cc/w/abc".into(),
            full_url: "https://w.wallhaven.cc/full/ab/wallhaven-abc.jpg".into(),
            thumb_url: "https://th.wallhaven.cc/lg/ab/abc.jpg".into(),
            thumb_fallback_url: None,
            license: None,
        };
        let urls = item.thumb_urls();
        assert_eq!(urls.len(), 2);
        assert_eq!(urls[0], "https://th.wallhaven.cc/lg/ab/abc.jpg");
        assert_eq!(urls[1], "https://w.wallhaven.cc/full/ab/wallhaven-abc.jpg");
    }

}
