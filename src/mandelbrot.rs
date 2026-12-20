use crate::complex::Complex;

/// Iterates z = z² + c, starting from z = 0.
///
/// Returns `Some(n)` if |z| exceeded 2 after `n` iterations, or `None`
/// if it stayed bounded for all `max_iter` iterations (so `c` is
/// presumed to be in the Mandelbrot set).
pub fn escape_time(c: Complex, max_iter: u32) -> Option<u32> {
    let mut z = Complex::new(0.0, 0.0);

    for i in 0..max_iter {
        if z.norm_sqr() > 4.0 {
            return Some(i);
        }
        z = z * z + c;
    }

    None
}

/// Maps a pixel to the complex number at the center of that pixel.
///
/// `center` is the point in the middle of the image, and `view_width` is how
/// wide the image is in the complex plane. The vertical axis uses the same
/// scale, so the image never stretches.
pub fn pixel_to_point(
    pixel: (usize, usize),
    image_size: (usize, usize),
    center: Complex,
    view_width: f64,
) -> Complex {
    let (px, py) = pixel;
    let (width, height) = image_size;
    let scale = view_width / width as f64;

    let x = (px as f64 + 0.5 - width as f64 / 2.0) * scale;
    let y = (py as f64 + 0.5 - height as f64 / 2.0) * scale;

    // Image rows grow downward, but the imaginary axis points up.
    Complex::new(center.re + x, center.im - y)
}

/// Turns an escape time into a gray level. Points in the set are black,
/// points that escape quickly are white, and points that take longer to
/// escape shade toward black near the boundary.
pub fn shade(escape: Option<u32>, max_iter: u32) -> u8 {
    match escape {
        None => 0,
        Some(n) => 255 - (n * 255 / max_iter) as u8,
    }
}

/// Renders the view into a grayscale buffer: one byte per pixel, rows from
/// top to bottom, each row left to right.
pub fn render(
    image_size: (usize, usize),
    center: Complex,
    view_width: f64,
    max_iter: u32,
) -> Vec<u8> {
    let (width, height) = image_size;
    let mut pixels = vec![0u8; width * height];

    for py in 0..height {
        for px in 0..width {
            let c = pixel_to_point((px, py), image_size, center, view_width);
            pixels[py * width + px] = shade(escape_time(c, max_iter), max_iter);
        }
    }

    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAX: u32 = 1000;

    #[test]
    fn origin_is_in_the_set() {
        assert_eq!(escape_time(Complex::new(0.0, 0.0), MAX), None);
    }

    #[test]
    fn minus_one_is_in_the_set() {
        // z cycles 0, -1, 0, -1, ... forever
        assert_eq!(escape_time(Complex::new(-1.0, 0.0), MAX), None);
    }

    #[test]
    fn minus_two_is_on_the_edge() {
        // z goes 0, -2, 2, 2, 2, ... |z| equals 2 but never exceeds it
        assert_eq!(escape_time(Complex::new(-2.0, 0.0), MAX), None);
    }

    #[test]
    fn one_escapes_after_three() {
        // z goes 0, 1, 2, 5 → |5|² = 25 > 4 on the check at i = 3
        assert_eq!(escape_time(Complex::new(1.0, 0.0), MAX), Some(3));
    }

    #[test]
    fn far_point_escapes_immediately() {
        // z goes 0, (2+2i)  |z|² = 8 > 4 on the check at i = 1
        assert_eq!(escape_time(Complex::new(2.0, 2.0), MAX), Some(1));
    }

    #[test]
    fn top_left_pixel_maps_to_upper_left() {
        // 4x2 image, 4 units wide -> 1 unit per pixel
        let p = pixel_to_point((0, 0), (4, 2), Complex::new(0.0, 0.0), 4.0);
        assert_eq!(p, Complex::new(-1.5, 0.5));
    }

    #[test]
    fn bottom_right_pixel_maps_to_lower_right() {
        let p = pixel_to_point((3, 1), (4, 2), Complex::new(0.0, 0.0), 4.0);
        assert_eq!(p, Complex::new(1.5, -0.5));
    }

    #[test]
    fn center_shifts_the_view() {
        let p = pixel_to_point((0, 0), (4, 2), Complex::new(-0.5, 0.0), 4.0);
        assert_eq!(p, Complex::new(-2.0, 0.5));
    }

    #[test]
    fn points_in_the_set_are_black() {
        assert_eq!(shade(None, 100), 0);
    }

    #[test]
    fn instant_escape_is_white() {
        assert_eq!(shade(Some(0), 100), 255);
    }

    #[test]
    fn escaping_points_are_never_black() {
        // Even the slowest escape must differ from the set itself.
        assert!(shade(Some(99), 100) > 0);
    }

    #[test]
    fn render_fills_every_pixel() {
        let pixels = render((8, 4), Complex::new(0.0, 0.0), 4.0, 50);
        assert_eq!(pixels.len(), 8 * 4);
    }

    #[test]
    fn render_goes_left_to_right() {
        // 2x1 image, 8 units wide: the left pixel lands on -2 (in the set),
        // the right pixel lands on 2 (escapes).
        let pixels = render((2, 1), Complex::new(0.0, 0.0), 8.0, 100);
        assert_eq!(pixels[0], 0);
        assert!(pixels[1] > 0);
    }
}
