use std::path::PathBuf;
use std::process::Command;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![extract_images])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
async fn extract_images(video_path: String, fps: f64) -> Result<String, String> {
    let video = PathBuf::from(&video_path);
    if !video.is_file() {
        return Err(format!("Video file not found: {video_path}"));
    }

    let stem = video
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("Could not read the video file name")?;

    let video_dir = video
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or("Could not determine the video's folder")?;
    let out_dir = video_dir.join(slugify(stem));
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| format!("Could not create output folder {}: {e}", out_dir.display()))?;

    let mut cmd = ffmpeg_command();
    cmd.args(["-y", "-i", &video_path, "-qscale:v", "2"]);
    if fps > 0.0 {
        cmd.args(["-vf", &format!("fps={fps}")]);
    }
    let output = cmd
        .arg(out_dir.join("frame_%06d.jpg"))
        .output()
        .map_err(|e| format!("Failed to run ffmpeg (is it installed and on PATH?): {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let last_lines: Vec<&str> = stderr.lines().rev().take(5).collect();
        return Err(format!(
            "ffmpeg failed: {}",
            last_lines.into_iter().rev().collect::<Vec<_>>().join(" ")
        ));
    }

    Ok(out_dir.to_string_lossy().into_owned())
}

fn ffmpeg_command() -> Command {
    let mut cmd = Command::new("ffmpeg");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn slugify(name: &str) -> String {
    let slug = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    if slug.is_empty() {
        "frames".into()
    } else {
        slug
    }
}
