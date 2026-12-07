use tempfile::TempDir;
use image::{RgbImage, Rgb};
use theme_manager::cache::thumbnail::{get_or_create_thumbnail, load_image_to_color_image};

#[test]
fn test_thumbnail_caching() {
    let temp = TempDir::new().unwrap();
    let img_path = temp.path().join("test.png");
    let img = RgbImage::from_pixel(100, 100, Rgb([255, 0, 0]));
    img.save(&img_path).unwrap();

    let cache_dir = temp.path().join("cache");
    let thumb_path = get_or_create_thumbnail(&img_path, &cache_dir, 50, 50).unwrap();
    assert!(thumb_path.exists());

    // Second call should hit the cache
    let thumb_path2 = get_or_create_thumbnail(&img_path, &cache_dir, 50, 50).unwrap();
    assert_eq!(thumb_path, thumb_path2);
}

#[test]
fn test_load_image_to_color_image() {
    let temp = TempDir::new().unwrap();
    let img_path = temp.path().join("test.png");
    let img = RgbImage::from_pixel(10, 10, Rgb([0, 255, 0]));
    img.save(&img_path).unwrap();

    let color_img = load_image_to_color_image(&img_path).expect("should load color image");
    assert_eq!(color_img.resolution(), [10, 10]);
    assert_eq!(color_img.pixels()[0], egui::Color32::from_rgb(0, 255, 0));
}
