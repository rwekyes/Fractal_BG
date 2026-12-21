use fractal_bg::complex::Complex;
use fractal_bg::mandelbrot::render;
use fractal_bg::palette::{Palette, Rgb};

fn main() -> image::ImageResult<()> {
    let image_size = (1920, 1080);
    let center = Complex::new(-0.75, 0.0);
    let view_width = 4.2;
    let max_iter = 200;

    let palette = Palette::new(vec![
        Rgb::new(0, 7, 100),
        Rgb::new(32, 107, 203),
        Rgb::new(237, 255, 255),
        Rgb::new(255, 170, 0),
        Rgb::new(0, 2, 0),
    ])
    .expect("The built-in palette has colors");

    let pixels = render(image_size, center, view_width, max_iter, &palette);

    let (width, height) = image_size;
    image::save_buffer(
        "mandelbrot.png",
        &pixels,
        width as u32,
        height as u32,
        image::ColorType::Rgb8,
    )?;

    println!("Wrote mandelbrot.png");
    Ok(())
}
