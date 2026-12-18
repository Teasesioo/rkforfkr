#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub version: String,
    pub loader: String,
    pub ram_mb: u32,
    pub mods: Vec<String>,
    pub last_played: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaRuntime {
    pub major: u32,
    pub path: String,
}

fn data_dir() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("koch-launcher");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn instances_file() -> PathBuf {
    data_dir().join("instances.json")
}

pub fn recommended_java(version: &str) -> u32 {
    if version.starts_with("26.") {
        25
    } else if version.starts_with("1.21") || version == "1.20.5" || version == "1.20.6" {
        21
    } else if version.starts_with("1.18") || version.starts_with("1.19") || version.starts_with("1.20") {
        17
    } else if version.starts_with("1.17") {
        16
    } else {
        8
    }
}

async fn download_if_missing(client: &reqwest::Client, url: &str, dest: &Path) -> Result<(), String> {
    if dest.exists() {
        return Ok(());
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Download failed ({url}): {e}"))?
        .bytes()
        .await
        .map_err(|e| format!("Read bytes failed ({url}): {e}"))?;
    fs::write(dest, &bytes).map_err(|e| e.to_string())
}

fn rule_allows_windows(lib: &serde_json::Value) -> bool {
    let Some(rules) = lib["rules"].as_array() else {
        return true;
    };
    let mut allowed = false;
    for rule in rules {
        let action = rule["action"].as_str().unwrap_or("allow");
        let os_match = match rule.get("os") {
            None => true,
            Some(os) => os["name"].as_str().map(|n| n == "windows").unwrap_or(true),
        };
        if os_match {
            allowed = action == "allow";
        }
    }
    allowed
}

#[tauri::command]
fn list_instances() -> Vec<Instance> {
    let path = instances_file();
    if let Ok(content) = fs::read_to_string(path) {
        if let Ok(items) = serde_json::from_str::<Vec<Instance>>(&content) {
            return items;
        }
    }
    vec![
        Instance {
            id: "inst-263".into(),
            name: "Vanilla+ 26.3".into(),
            version: "26.3".into(),
            loader: "fabric".into(),
            ram_mb: 6144,
            mods: vec!["koch Badge".into(), "Sodium".into(), "Iris Shaders".into(), "Fabric API".into()],
            last_played: "Сегодня".into(),
        },
        Instance {
            id: "inst-12111".into(),
            name: "Survival Co-op".into(),
            version: "1.21.11".into(),
            loader: "neoforge".into(),
            ram_mb: 4096,
            mods: vec!["Lithium".into(), "e4mc".into()],
            last_played: "Вчера".into(),
        },
    ]
}

#[tauri::command]
fn save_instances(instances: Vec<Instance>) -> Result<(), String> {
    let json = serde_json::to_string_pretty(&instances).map_err(|e| e.to_string())?;
    fs::write(instances_file(), json).map_err(|e| e.to_string())
}

#[tauri::command]
async fn fetch_modrinth_search(
    query: String,
    project_type: String,
    version: Option<String>,
    index: Option<String>,
) -> Result<serde_json::Value, String> {
    let mut facets: Vec<Vec<String>> = vec![vec![format!("project_type:{project_type}")]];
    if let Some(v) = version {
        if !v.trim().is_empty() {
            facets.push(vec![format!("versions:{v}")]);
        }
    }
    let facets_json = serde_json::to_string(&facets).map_err(|e| e.to_string())?;
    let client = reqwest::Client::builder()
        .user_agent("koch-launcher/0.2.0")
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get("https://api.modrinth.com/v2/search")
        .query(&[
            ("query", query.as_str()),
            ("limit", "20"),
            ("index", index.as_deref().unwrap_or("relevance")),
            ("facets", facets_json.as_str()),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?;

    resp.json::<serde_json::Value>()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fetch_supported_versions() -> Result<Vec<String>, String> {
    let url = "https://launchermeta.mojang.com/mc/game/version_manifest_v2.json";
    let body: serde_json::Value = reqwest::get(url)
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let versions = body["versions"]
        .as_array()
        .ok_or("Invalid manifest format")?
        .iter()
        .filter_map(|v| {
            let id = v["id"].as_str()?;
            let kind = v["type"].as_str()?;
            if kind == "release" {
                Some(id.to_string())
            } else {
                None
            }
        })
        .collect();
    Ok(versions)
}

#[tauri::command]
fn detect_java_runtimes() -> Vec<JavaRuntime> {
    let mut found = Vec::new();
    if let Ok(output) = Command::new("java").arg("-version").output() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let major = if stderr.contains("\"25") {
            25
        } else if stderr.contains("\"21") {
            21
        } else if stderr.contains("\"17") {
            17
        } else if stderr.contains("\"16") {
            16
        } else if stderr.contains("1.8") {
            8
        } else {
            0
        };
        found.push(JavaRuntime {
            major,
            path: "java".into(),
        });
    }
    found
}

#[tauri::command]
async fn launch_instance(app: tauri::AppHandle, instance: Instance, nickname: String) -> Result<String, String> {
    let java_ver = recommended_java(&instance.version);
    let root = data_dir();
    let inst_dir = root.join("instances").join(&instance.id);
    let mods_dir = inst_dir.join("mods");
    let libs_dir = root.join("libraries");
    let versions_dir = root.join("versions").join(&instance.version);
    let assets_dir = root.join("assets");
    let natives_dir = versions_dir.join("natives");

    fs::create_dir_all(&mods_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&versions_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&natives_dir).map_err(|e| e.to_string())?;

    // Always auto-install bundled built-in koch-badge.jar for Fabric instances
    if instance.loader.eq_ignore_ascii_case("fabric") {
        if let Ok(res_dir) = app.path().resource_dir() {
            let bundled = res_dir.join("resources").join("koch-badge.jar");
            if bundled.exists() {
                let _ = fs::copy(bundled, mods_dir.join("koch-badge.jar"));
            }
        }
    }

    // Ensure Java is installed
    let java_check = Command::new("java").arg("-version").output();
    if java_check.is_err() {
        return Err(format!(
            "Java не найдена в PATH! Установи Java {} (Adoptium Temurin) и попробуй снова.",
            java_ver
        ));
    }

    let client = reqwest::Client::builder()
        .user_agent("koch-launcher/0.2.0")
        .build()
        .map_err(|e| e.to_string())?;

    // 1. Fetch official Mojang version manifest & version metadata JSON
    let ver_json_path = versions_dir.join(format!("{}.json", instance.version));
    if !ver_json_path.exists() {
        let manifest: serde_json::Value = client
            .get("https://launchermeta.mojang.com/mc/game/version_manifest_v2.json")
            .send()
            .await
            .map_err(|e| format!("Не удалось получить список версий Mojang: {e}"))?
            .json()
            .await
            .map_err(|e| e.to_string())?;

        let meta_url = manifest["versions"]
            .as_array()
            .and_then(|arr| arr.iter().find(|v| v["id"].as_str() == Some(&instance.version)))
            .and_then(|v| v["url"].as_str())
            .ok_or_else(|| format!("Версия {} не найдена в manifest Mojang", instance.version))?;

        download_if_missing(&client, meta_url, &ver_json_path).await?;
    }

    let meta_str = fs::read_to_string(&ver_json_path).map_err(|e| e.to_string())?;
    let meta: serde_json::Value = serde_json::from_str(&meta_str).map_err(|e| e.to_string())?;

    // 2. Download client.jar
    let client_jar = versions_dir.join(format!("{}.jar", instance.version));
    if let Some(jar_url) = meta["downloads"]["client"]["url"].as_str() {
        download_if_missing(&client, jar_url, &client_jar).await?;
    }

    // 3. Download required libraries & build classpath
    let mut classpath: Vec<String> = Vec::new();
    if let Some(libs) = meta["libraries"].as_array() {
        for lib in libs {
            if !rule_allows_windows(lib) {
                continue;
            }
            if let (Some(path_rel), Some(url)) = (
                lib["downloads"]["artifact"]["path"].as_str(),
                lib["downloads"]["artifact"]["url"].as_str(),
            ) {
                let dest = libs_dir.join(path_rel);
                if download_if_missing(&client, url, &dest).await.is_ok() {
                    classpath.push(dest.to_string_lossy().to_string());
                }
            }
        }
    }
    classpath.push(client_jar.to_string_lossy().to_string());

    // 4. Download asset index JSON
    let asset_index_id = meta["assetIndex"]["id"].as_str().unwrap_or("legacy").to_string();
    if let Some(ai_url) = meta["assetIndex"]["url"].as_str() {
        let ai_path = assets_dir.join("indexes").join(format!("{asset_index_id}.json"));
        let _ = download_if_missing(&client, ai_url, &ai_path).await;
    }

    let main_class = meta["mainClass"]
        .as_str()
        .unwrap_or("net.minecraft.client.main.Main");

    let sep = if cfg!(windows) { ";" } else { ":" };
    let cp_joined = classpath.join(sep);

    // Offline UUID (deterministic from nickname)
    let offline_uuid = format!("00000000-0000-3000-8000-{:012x}", nickname.bytes().fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b as u64)) & 0xffffffffffff);

    let mut cmd = Command::new("java");
    cmd.arg(format!("-Xmx{}M", instance.ram_mb))
        .arg(format!("-Djava.library.path={}", natives_dir.display()))
        .arg("-cp")
        .arg(&cp_joined)
        .arg(main_class)
        .arg("--username").arg(&nickname)
        .arg("--version").arg(&instance.version)
        .arg("--gameDir").arg(inst_dir.display().to_string())
        .arg("--assetsDir").arg(assets_dir.display().to_string())
        .arg("--assetIndex").arg(&asset_index_id)
        .arg("--uuid").arg(&offline_uuid)
        .arg("--accessToken").arg("0")
        .arg("--userType").arg("legacy")
        .current_dir(&inst_dir);

    cmd.spawn().map_err(|e| format!("Не удалось запустить java: {e}"))?;

    Ok(format!(
        "Запущен Minecraft {} ({}, Java {}, {} MB) от имени {}",
        instance.version, instance.loader, java_ver, instance.ram_mb, nickname
    ))
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_instances,
            save_instances,
            fetch_modrinth_search,
            fetch_supported_versions,
            detect_java_runtimes,
            launch_instance
        ])
        .run(tauri::generate_context!())
        .expect("error while running koch launcher");
}
