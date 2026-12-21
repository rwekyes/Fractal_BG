/// A color with 8 bits per channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Blends from `self` toward `other`: `t = 0.0` gives `self`,
    /// `t = 1.0` gives `other`.
    pub fn lerp(self, other: Rgb, t: f64) -> Rgb {
        let mix = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t).round() as u8;
        Rgb::new(
            mix(self.r, other.r),
            mix(self.g, other.g),
            mix(self.b, other.b),
        )
    }
}

/// Why a palette couldn't be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteError {
    /// A palette needs at least one color.
    Empty,
}

/// Colors spread evenly from `t = 0.0` to `t = 1.0`, blended in between.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    stops: Vec<Rgb>,
}

/// The color for points inside the set.
pub const INSIDE: Rgb = Rgb::new(0, 0, 0);

impl Palette {
    pub fn new(stops: Vec<Rgb>) -> Result<Self, PaletteError> {
        if stops.is_empty() {
            return Err(PaletteError::Empty);
        }
        Ok(Self { stops })
    }

    /// The color at position `t`: 0.0 is the first stop and 1.0 is the
    /// last. Values outside 0..1 are clamped.
    pub fn color_at(&self, t: f64) -> Rgb {
        let last = self.stops.len() - 1;
        if last == 0 {
            return self.stops[0];
        }
        let pos = t.clamp(0.0, 1.0) * last as f64;
        let i = (pos as usize).min(last - 1);
        self.stops[i].lerp(self.stops[i + 1], pos - i as f64)
    }

    /// The color for an escape time from `escape_time`. Points that escape
    /// at once get the first stop, points that take `max_iter` steps get
    /// the last, and points inside the set get `INSIDE`.
    pub fn color_for(&self, escape: Option<u32>, max_iter: u32) -> Rgb {
        match escape {
            None => INSIDE,
            Some(n) => self.color_at(f64::from(n) / f64::from(max_iter)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_endpoints_return_the_inputs() {
        let black = Rgb::new(0, 0, 0);
        let white = Rgb::new(255, 255, 255);
        assert_eq!(black.lerp(white, 0.0), black);
        assert_eq!(black.lerp(white, 1.0), white);
    }

    #[test]
    fn lerp_halfway_mixes_each_channel() {
        let a = Rgb::new(0, 100, 200);
        let b = Rgb::new(100, 200, 0);
        assert_eq!(a.lerp(b, 0.5), Rgb::new(50, 150, 100));
    }

    fn reds() -> Palette {
        Palette::new(vec![
            Rgb::new(0, 0, 0),
            Rgb::new(100, 0, 0),
            Rgb::new(200, 0, 0),
        ])
        .unwrap()
    }

    #[test]
    fn empty_palette_is_an_error() {
        assert_eq!(Palette::new(vec![]), Err(PaletteError::Empty));
    }

    #[test]
    fn single_color_palette_is_that_color_everywhere() {
        let red = Rgb::new(255, 0, 0);
        let palette = Palette::new(vec![red]).unwrap();
        assert_eq!(palette.color_at(0.0), red);
        assert_eq!(palette.color_at(0.7), red);
    }

    #[test]
    fn color_at_hits_each_stop() {
        let palette = reds();
        assert_eq!(palette.color_at(0.0), Rgb::new(0, 0, 0));
        assert_eq!(palette.color_at(0.5), Rgb::new(100, 0, 0));
        assert_eq!(palette.color_at(1.0), Rgb::new(200, 0, 0));
    }

    #[test]
    fn color_at_blends_between_stops() {
        assert_eq!(reds().color_at(0.25), Rgb::new(50, 0, 0));
    }

    #[test]
    fn color_at_clamps_out_of_range() {
        let palette = reds();
        assert_eq!(palette.color_at(-1.0), Rgb::new(0, 0, 0));
        assert_eq!(palette.color_at(2.0), Rgb::new(200, 0, 0));
    }

    #[test]
    fn points_in_the_set_get_the_inside_color() {
        let white = Palette::new(vec![Rgb::new(255, 255, 255)]).unwrap();
        assert_eq!(white.color_for(None, 100), INSIDE);
    }

    #[test]
    fn escape_time_maps_across_the_palette() {
        let palette = reds();
        assert_eq!(palette.color_for(Some(0), 100), Rgb::new(0, 0, 0));
        assert_eq!(palette.color_for(Some(50), 100), Rgb::new(100, 0, 0));
        assert_eq!(palette.color_for(Some(100), 100), Rgb::new(200, 0, 0));
    }
}
