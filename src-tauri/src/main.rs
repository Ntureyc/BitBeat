#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use reqwest::{Client, Url};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tokio::{fs, io::AsyncWriteExt, sync::Mutex};

type Result<T> = std::result::Result<T, String>;
const API: &str = "https://api.mp3quran.net/v4/";
const MAX: u64 = 320 * 1024 * 1024;
const VOICES: &str = include_str!("../../src/data/voices.json");

struct Net {
    client: Client,
    next: Mutex<Instant>,
    writes: Mutex<()>,
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn key(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn endpoint(kind: &str, id: u32, n: u32, lang: &str) -> Result<String> {
    if !matches!(lang, "ar" | "bn" | "en") {
        return Err("locale".into());
    }
    if kind == "catalog" {
        return Ok(format!("recitations?all=true&locale={lang}"));
    }
    if !(1..=114).contains(&n) || id == 0 {
        return Err("chapter".into());
    }
    if let Some(code) = kind.strip_prefix("text:") {
        if code.is_empty()
            || code.len() > 60
            || !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err("edition".into());
        }
        return Ok(format!("surahs/{n}/text?riwayah={code}"));
    }
    let root = format!("recitations/{id}/surahs/{n}");
    match kind {
        "files" => Ok(root),
        "time" => Ok(format!("{root}/ayah-timings?include=text")),
        _ => Err("route".into()),
    }
}
#[tauri::command]
async fn api(
    app: AppHandle,
    net: State<'_, Net>,
    kind: String,
    id: u32,
    n: u32,
    lang: String,
) -> Result<Value> {
    let route = endpoint(&kind, id, n, &lang)?;
    let dir = app.path().app_cache_dir().map_err(err)?.join("v4");
    let path = dir.join(key(&route));
    let old = fs::read(&path)
        .await
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
    if let Some(ref data) = old {
        let age = fs::metadata(&path)
            .await
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.elapsed().ok());
        if age.is_some_and(|d| d.as_secs() < if kind == "catalog" { 86400 } else { 604800 }) {
            return Ok(data.clone());
        }
    }
    let request = async {
        let mut gate = net.next.lock().await;
        if *gate > Instant::now() + Duration::from_secs(2) {
            return Err("rate".to_owned());
        }
        tokio::time::sleep_until((*gate).into()).await;
        *gate = Instant::now() + Duration::from_millis(180);
        drop(gate);
        let response = net
            .client
            .get(format!("{API}{route}"))
            .timeout(Duration::from_secs(12))
            .send()
            .await
            .map_err(err)?;
        if response.status().as_u16() == 429 {
            let delay = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok()?.parse::<u64>().ok())
                .unwrap_or(60);
            *net.next.lock().await = Instant::now() + Duration::from_secs(delay.clamp(2, 3600));
            return Err("rate".to_owned());
        }
        let mut response = response.error_for_status().map_err(err)?;
        let mut bytes = Vec::new();
        while let Some(b) = response.chunk().await.map_err(err)? {
            if bytes.len() + b.len() > 5_000_000 {
                return Err("size".into());
            }
            bytes.extend_from_slice(&b);
        }
        let mut v: Value = serde_json::from_slice(&bytes).map_err(err)?;
        let data = v["data"].take();
        if data.is_null() {
            return Err("invalid".to_owned());
        }
        if fs::create_dir_all(&dir).await.is_ok() {
            let _ = fs::write(&path, data.to_string()).await;
        }
        Ok(data)
    }
    .await;
    request.or_else(|e| old.ok_or(e))
}

fn allowed(raw: &str) -> Result<Option<String>> {
    let u = Url::parse(raw).map_err(err)?;
    let host = u.host_str().unwrap_or("");
    if u.scheme() != "https"
        || u.port().is_some()
        || !u.username().is_empty()
        || u.password().is_some()
    {
        return Err("origin".into());
    }
    if host.ends_with(".mp3quran.net")
        && (u.path().ends_with(".mp3") || u.path().ends_with(".opus") || u.path().ends_with(".ogg"))
    {
        return Ok(None);
    }
    let voices: Value = serde_json::from_str(VOICES).map_err(err)?;
    voices
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["audio_url"] == raw)
        .and_then(|a| a["sha256"].as_str())
        .map(|hash| Some(hash.to_string()))
        .ok_or("rights".into())
}
async fn directory(app: &AppHandle) -> Result<PathBuf> {
    let dir = app.path().app_data_dir().map_err(err)?.join("audio");
    fs::create_dir_all(&dir).await.map_err(err)?;
    Ok(dir)
}
#[tauri::command]
async fn download(app: AppHandle, net: State<'_, Net>, url: String) -> Result<String> {
    let hash = allowed(&url)?;
    let _guard = net.writes.lock().await;
    let dir = directory(&app).await?;
    let ext = if url.ends_with(".mp3") { "mp3" } else { "ogg" };
    let name = format!("{}.{ext}", key(&url));
    let dest = dir.join(&name);
    if dest.is_file() {
        return Ok(dest.to_string_lossy().into());
    }
    let mirror = option_env!("SAUT_VOICE_MIRROR")
        .unwrap_or_default()
        .trim_end_matches('/');
    let mut target = url.clone();
    if let Some(digest) = hash.as_ref() {
        if !mirror.is_empty() {
            let base = Url::parse(mirror).map_err(err)?;
            if base.scheme() != "https"
                || !base.username().is_empty()
                || base.password().is_some()
                || base.query().is_some()
                || base.fragment().is_some()
            {
                return Err("mirror".into());
            }
            target = format!("{mirror}/{digest}.mp3");
        }
    }
    let mut response = net
        .client
        .get(&target)
        .timeout(Duration::from_secs(600))
        .send()
        .await
        .map_err(err)?
        .error_for_status()
        .map_err(err)?;
    let length = response.content_length();
    let mime = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if length.unwrap_or(0) > MAX
        || !(mime.starts_with("audio/")
            || mime.starts_with("application/octet-stream")
            || mime.starts_with("application/ogg"))
    {
        return Err("type".into());
    }
    let tmp = dir.join("transfer.part");
    let result = async {
        let mut file = fs::File::create(&tmp).await.map_err(err)?;
        let mut sha = Sha256::new();
        let mut size = 0;
        while let Some(chunk) = response.chunk().await.map_err(err)? {
            size += chunk.len() as u64;
            if size > MAX {
                return Err("size".to_string());
            }
            sha.update(&chunk);
            file.write_all(&chunk).await.map_err(err)?;
        }
        if size < 128
            || length.is_some_and(|l| size != l)
            || hash.is_some_and(|h| format!("{:x}", sha.finalize()) != h)
        {
            return Err("integrity".to_owned());
        }
        file.flush().await.map_err(err)?;
        drop(file);
        fs::rename(&tmp, &dest).await.map_err(err)?;
        Ok(dest.to_string_lossy().into_owned())
    }
    .await;
    if result.is_err() {
        let _ = fs::remove_file(tmp).await;
    }
    result
}
#[tauri::command]
async fn remove_copy(app: AppHandle, net: State<'_, Net>, path: String) -> Result<()> {
    let _guard = net.writes.lock().await;
    let p = PathBuf::from(path);
    let dir = directory(&app).await?;
    if p.parent() != Some(dir.as_path())
        || !p
            .file_stem()
            .and_then(|v| v.to_str())
            .is_some_and(|k| k.len() == 64 && k.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err("path".into());
    }
    if p.exists() {
        fs::remove_file(p).await.map_err(err)?;
    }
    Ok(())
}
#[tauri::command]
async fn import_files(app: AppHandle, net: State<'_, Net>) -> Result<Vec<Value>> {
    let picker = app.dialog().file().add_filter(
        "Audio",
        &["mp3", "m4a", "ogg", "flac", "wav", "aac", "webm"],
    );
    let files = tauri::async_runtime::spawn_blocking(move || picker.blocking_pick_files())
        .await
        .map_err(err)?
        .unwrap_or_default();
    let dir = directory(&app).await?;
    let _guard = net.writes.lock().await;
    let mut out = vec![];
    for file in files {
        let p = file.into_path().map_err(err)?;
        let ext = p
            .extension()
            .and_then(|x| x.to_str())
            .unwrap_or("")
            .to_lowercase();
        if !matches!(
            ext.as_str(),
            "mp3" | "m4a" | "ogg" | "flac" | "wav" | "aac" | "webm"
        ) {
            continue;
        }
        let id = key(&p.to_string_lossy());
        let dest = dir.join(format!("{id}.{ext}"));
        if dest != p && !dest.exists() {
            let tmp = dir.join("import.part");
            fs::copy(&p, &tmp).await.map_err(err)?;
            fs::rename(tmp, &dest).await.map_err(err)?;
        }
        out.push(json!({"id":id,"title":p.file_stem().unwrap_or_default().to_string_lossy(),"path":dest}));
    }
    Ok(out)
}
fn main() {
    let client = Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            let u = attempt.url();
            if attempt.previous().len() < 4
                && u.scheme() == "https"
                && u.host_str().is_some_and(|h| h.ends_with(".mp3quran.net"))
            {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .user_agent("Saut/1.0")
        .build()
        .expect("TLS client");
    tauri::Builder::default()
        .manage(Net {
            client,
            next: Mutex::new(Instant::now()),
            writes: Mutex::new(()),
        })
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            api,
            download,
            remove_copy,
            import_files
        ])
        .run(tauri::generate_context!())
        .expect("Saut desktop");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rights_scope() {
        assert!(allowed("https://server6.mp3quran.net/akdr/001.mp3").is_ok());
        for u in [
            "https://mp3quran.net.example.org/test.mp3",
            "http://server6.mp3quran.net/a.mp3",
            "https://nasheed.lomeyo.com/audio/unverified.mp3",
            "file:///tmp/a",
        ] {
            assert!(allowed(u).is_err())
        }
        let a: Value = serde_json::from_str(VOICES).unwrap();
        for v in a.as_array().unwrap() {
            assert_eq!(
                allowed(v["audio_url"].as_str().unwrap())
                    .unwrap()
                    .unwrap()
                    .len(),
                64
            )
        }
    }
    #[test]
    fn valid_routes() {
        for n in 1..=114 {
            assert!(endpoint("time", 1, n, "bn").is_ok())
        }
        assert!(endpoint("files", 1, 115, "en").is_err());
        assert!(endpoint("catalog", 0, 0, "/").is_err());
        assert!(endpoint("text:../bad", 1, 1, "en").is_err());
        assert_eq!(
            endpoint("text:hafs_an_asim", 1, 1, "en").unwrap(),
            "surahs/1/text?riwayah=hafs_an_asim"
        );
    }
}
