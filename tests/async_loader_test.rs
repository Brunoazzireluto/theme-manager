use tempfile::TempDir;
use image::{RgbImage, Rgb};
use theme_manager::cache::thumbnail::{AsyncThumbnailLoader, ThumbnailStatus};

#[test]
fn test_async_thumbnail_loader() {
    let temp = TempDir::new().unwrap();
    let img_path = temp.path().join("test.png");
    let img = RgbImage::from_pixel(10, 10, Rgb([100, 150, 200]));
    img.save(&img_path).unwrap();

    let cache_dir = temp.path().join("cache");
    let loader = AsyncThumbnailLoader::new(cache_dir);

    // Request load
    loader.request_load(img_path.clone(), 50, 50);

    // Wait briefly for background thread to produce result
    std::thread::sleep(std::time::Duration::from_millis(100));

    let mut results = loader.drain_results();
    assert_eq!(results.len(), 1);
    let (path, status) = results.pop().unwrap();
    assert_eq!(path, img_path);
    match status {
        ThumbnailStatus::Success(color_img) => {
            assert_eq!(color_img.resolution(), [10, 10]);
        }
        ThumbnailStatus::Failed(err) => panic!("Expected success, got error: {}", err),
    }
}
