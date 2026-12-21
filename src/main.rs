use fractal_bg::complex::Complex;
use fractal_bg::mandelbrot::render;

fn main() -> image::ImageResult<()> {
    let image_size = (1920, 1080);
    let center = Complex::new(-0.75, 0.0);
    let view_width = 4.2;
    let max_iter = 200;

    let pixels = render(image_size, center, view_width, max_iter);

    let (width, height) = image_size;
    image::save_buffer(
        "mandelbrot.png",
        &pixels,
        width as u32,
        height as u32,
        image::ColorType::L8,
    )?;

    println!("Wrote mandelbrot.png");
    Ok(())
}
