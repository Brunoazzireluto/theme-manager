use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use sha2::{Digest, Sha256};
use image::GenericImageView;

pub fn default_cache_dir() -> PathBuf {
    if let Some(cache) = directories::BaseDirs::new() {
        cache.cache_dir().join("omarchy-theme-manager/thumbnails")
    } else {
        PathBuf::from("/tmp/omarchy-theme-manager/thumbnails")
    }
}

pub fn compute_image_hash(image_path: &Path, max_width: u32, max_height: u32) -> String {
    let mut hasher = Sha256::new();
    let canonical = fs::canonicalize(image_path).unwrap_or_else(|_| image_path.to_path_buf());
    hasher.update(canonical.to_string_lossy().as_bytes());

    if let Ok(metadata) = fs::metadata(image_path) {
        hasher.update(metadata.len().to_le_bytes());
        if let Ok(mtime) = metadata.modified() {
            if let Ok(duration) = mtime.duration_since(std::time::UNIX_EPOCH) {
                hasher.update(duration.as_secs().to_le_bytes());
            }
        }
    }

    hasher.update(max_width.to_le_bytes());
    hasher.update(max_height.to_le_bytes());

    let result = hasher.finalize();
    format!("{:x}", result)
}

pub fn get_or_create_thumbnail(
    image_path: &Path,
    cache_dir: &Path,
    max_width: u32,
    max_height: u32,
) -> Result<PathBuf, String> {
    if !image_path.is_file() {
        return Err(format!("File does not exist: {:?}", image_path));
    }

    fs::create_dir_all(cache_dir).map_err(|e| e.to_string())?;

    let hash = compute_image_hash(image_path, max_width, max_height);
    let cached_path = cache_dir.join(format!("{}.jpg", hash));

    if cached_path.is_file() {
        return Ok(cached_path);
    }

    let img = image::open(image_path).map_err(|e| format!("Failed to open image: {}", e))?;
    let (width, height) = img.dimensions();

    let thumb = if width > max_width || height > max_height {
        img.thumbnail(max_width, max_height)
    } else {
        img
    };

    let rgb_thumb = thumb.to_rgb8();
    rgb_thumb
        .save(&cached_path)
        .map_err(|e| format!("Failed to save thumbnail: {}", e))?;

    Ok(cached_path)
}

pub fn load_image_to_color_image(image_path: &Path) -> Result<egui::ColorImage, String> {
    let img = image::open(image_path).map_err(|e| format!("Failed to open image: {}", e))?;
    let size = [img.width() as usize, img.height() as usize];
    let rgba = img.to_rgba8();
    let pixels = rgba.as_raw();

    Ok(egui::ColorImage::from_rgba_unmultiplied(size, pixels))
}

#[derive(Debug)]
pub enum ThumbnailStatus {
    Success(egui::ColorImage),
    Failed(String),
}

pub struct AsyncThumbnailLoader {
    request_tx: Sender<(PathBuf, u32, u32)>,
    result_rx: Receiver<(PathBuf, ThumbnailStatus)>,
}

impl AsyncThumbnailLoader {
    pub fn new(cache_dir: PathBuf) -> Self {
        let (request_tx, request_rx) = channel::<(PathBuf, u32, u32)>();
        let (result_tx, result_rx) = channel::<(PathBuf, ThumbnailStatus)>();

        thread::spawn(move || {
            while let Ok((path, width, height)) = request_rx.recv() {
                let res = get_or_create_thumbnail(&path, &cache_dir, width, height)
                    .and_then(|thumb_path| load_image_to_color_image(&thumb_path));

                let status = match res {
                    Ok(img) => ThumbnailStatus::Success(img),
                    Err(e) => ThumbnailStatus::Failed(e),
                };
                let _ = result_tx.send((path, status));
            }
        });

        Self {
            request_tx,
            result_rx,
        }
    }

    pub fn request_load(&self, path: PathBuf, width: u32, height: u32) {
        let _ = self.request_tx.send((path, width, height));
    }

    pub fn drain_results(&self) -> Vec<(PathBuf, ThumbnailStatus)> {
        let mut results = Vec::new();
        while let Ok(res) = self.result_rx.try_recv() {
            results.push(res);
        }
        results
    }
}
