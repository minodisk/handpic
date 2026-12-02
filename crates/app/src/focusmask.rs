use std::sync::Arc;

use gpui_kit::{AppContext, Context, RenderImage};

use crate::{
    Handpic,
    peaking::{self, Job, Overlay, View},
};

/// The smoothed `|gx| + |gy|` of the 3x3 Sobel on the luminance at and below
/// which a pixel is left clear.
pub const MASK_THRESHOLD: f32 = 60.;
/// How far above `MASK_THRESHOLD` the smoothed edge reaches `MASK_OPACITY`,
/// so the regions' edges are soft.
pub const MASK_RAMP: f32 = 60.;
/// The painted pixels' highest opacity, 0 to 1.
pub const MASK_OPACITY: f32 = 0.6;
/// The painted pixels' color, as RGB.
pub const MASK_COLOR: [u8; 3] = [0x2f, 0xd2, 0x7a];
/// The fit view's box radius is the drawn image's long edge over this...
pub const FIT_RADIUS_DIVISOR: u32 = 200;
/// ...and at least this.
pub const FIT_RADIUS_MIN: usize = 3;
/// The 1:1 crop's box radius, in native JPEG pixels.
pub const CROP_RADIUS: usize = 12;

/// The box radius of the smoothing in `view` drawn at `width` x `height`
/// device pixels: in the fit view after its long edge, so the regions keep
/// their size across window sizes and display scales.
pub fn radius(view: View, width: u32, height: u32) -> usize {
    match view {
        View::Fit => FIT_RADIUS_MIN.max((width.max(height) / FIT_RADIUS_DIVISOR) as usize),
        View::Crop => CROP_RADIUS,
    }
}

/// The focus mask of a `width` x `height` BGRA image: BGRA of the same size,
/// `MASK_COLOR` in straight alpha where the Sobel magnitude, smoothed by two
/// box blurs of `radius`, clears `MASK_THRESHOLD`, ramping up to
/// `MASK_OPACITY`, and transparent elsewhere.
pub fn mask(bgra: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let mut overlay = vec![0u8; width * height * 4];
    if width < 3 || height < 3 {
        return overlay;
    }
    let luma = peaking::luma(bgra, width, height);
    let mut magnitude = vec![0f32; width * height];
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let here = y * width + x;
            magnitude[here] = peaking::sobel(&luma, width, here) as f32;
        }
    }
    for _ in 0..2 {
        blur(&mut magnitude, width, height, radius);
    }
    let [red, green, blue] = MASK_COLOR;
    for (pixel, &m) in overlay.as_chunks_mut::<4>().0.iter_mut().zip(&magnitude) {
        let alpha = alpha_of(m);
        if alpha > 0 {
            *pixel = [blue, green, red, alpha];
        }
    }
    overlay
}

fn alpha_of(magnitude: f32) -> u8 {
    let ramp = ((magnitude - MASK_THRESHOLD) / MASK_RAMP).clamp(0., 1.);
    (ramp * MASK_OPACITY * 255.).round() as u8
}

/// A box blur of `radius` along the rows, then the columns, each window
/// clipped at the borders and divided by the values it holds.
fn blur(values: &mut [f32], width: usize, height: usize, radius: usize) {
    let mut sums = Vec::new();
    for y in 0..height {
        box_line(values, y * width, 1, width, radius, &mut sums);
    }
    for x in 0..width {
        box_line(values, x, width, height, radius, &mut sums);
    }
}

/// The box of `radius` over the `n` values `stride` apart from `start`, by
/// their running sums.
fn box_line(
    values: &mut [f32],
    start: usize,
    stride: usize,
    n: usize,
    radius: usize,
    sums: &mut Vec<f64>,
) {
    sums.clear();
    sums.push(0.);
    let mut sum = 0.;
    for i in 0..n {
        sum += f64::from(values[start + i * stride]);
        sums.push(sum);
    }
    for i in 0..n {
        let low = i.saturating_sub(radius);
        let high = (i + radius).min(n - 1) + 1;
        values[start + i * stride] = ((sums[high] - sums[low]) / (high - low) as f64) as f32;
    }
}

/// The mask of `source` drawn in `view` at `width` x `height`, resized as
/// peaking's is.
pub fn compute(source: &RenderImage, view: View, width: u32, height: u32) -> Overlay {
    let radius = radius(view, width, height);
    peaking::overlay_of("mask", source, width, height, |pixels, w, h| {
        mask(pixels, w, h, radius)
    })
}

/// Compute the mask `job` asks for in `view` on the background executor,
/// then hand it to the view.
pub fn send(job: Job<Arc<RenderImage>>, view: View, cx: &mut Context<Handpic>) {
    let Job {
        tag,
        source,
        width,
        height,
    } = job;
    cx.spawn(async move |this, cx| {
        let overlay = cx
            .background_spawn(async move { compute(&source, view, width, height) })
            .await;
        this.update(cx, |this, cx| this.mask_arrived(tag, overlay, cx))
            .ok();
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::{
        CROP_RADIUS, FIT_RADIUS_MIN, MASK_COLOR, MASK_OPACITY, MASK_THRESHOLD, View, blur, mask,
        radius,
    };

    fn gray(width: usize, height: usize, value: impl Fn(usize, usize) -> u8) -> Vec<u8> {
        let mut pixels = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            for x in 0..width {
                let v = value(x, y);
                pixels.extend_from_slice(&[v, v, v, 255]);
            }
        }
        pixels
    }

    /// Two-pixel vertical stripes of `low` and `low + step`, whose Sobel is
    /// `4 * step` at every pixel off the border.
    fn stripes(x: usize, low: u8, step: u8) -> u8 {
        if (x / 2).is_multiple_of(2) {
            low
        } else {
            low + step
        }
    }

    fn alpha(overlay: &[u8], width: usize, x: usize, y: usize) -> u8 {
        overlay[(y * width + x) * 4 + 3]
    }

    fn painted(overlay: &[u8]) -> usize {
        overlay.chunks(4).filter(|p| p[3] != 0).count()
    }

    #[test]
    fn a_flat_image_paints_nothing() {
        assert_eq!(painted(&mask(&gray(32, 24, |_, _| 128), 32, 24, 3)), 0);
    }

    #[test]
    fn a_textured_area_is_painted_and_a_flat_area_away_from_it_is_not() {
        let image = gray(
            64,
            64,
            |x, _| if x < 24 { stripes(x, 50, 100) } else { 120 },
        );
        let overlay = mask(&image, 64, 64, 3);
        assert!(alpha(&overlay, 64, 10, 32) > 0);
        assert_eq!(alpha(&overlay, 64, 56, 32), 0);
    }

    #[test]
    fn painted_pixels_are_the_mask_color_up_to_the_opacity_in_bgra_of_the_images_size() {
        let image = gray(40, 30, |x, _| stripes(x, 20, 200));
        let overlay = mask(&image, 40, 30, 3);
        assert_eq!(overlay.len(), 40 * 30 * 4);
        assert!(painted(&overlay) > 0);
        let [r, g, b] = MASK_COLOR;
        let most = (MASK_OPACITY * 255.).round() as u8;
        for p in overlay.chunks(4).filter(|p| p[3] != 0) {
            assert_eq!(p[..3], [b, g, r]);
            assert!(p[3] <= most, "{}", p[3]);
        }
        assert_eq!(alpha(&overlay, 40, 20, 15), most);
    }

    #[test]
    fn an_edge_response_under_the_threshold_paints_nothing() {
        let step = (MASK_THRESHOLD / 4.) as u8 - 1;
        let overlay = mask(&gray(32, 32, |x, _| stripes(x, 100, step)), 32, 32, 3);
        assert_eq!(painted(&overlay), 0);
    }

    #[test]
    fn the_box_blur_keeps_a_uniform_field_uniform_up_to_the_edge() {
        let mut values = vec![7.5f32; 9 * 5];
        blur(&mut values, 9, 5, 3);
        blur(&mut values, 9, 5, 3);
        for v in values {
            assert!((v - 7.5).abs() < 1e-5, "{v}");
        }
    }

    #[test]
    fn the_box_blur_averages_the_window_it_holds() {
        let mut values = vec![0f32, 0., 9., 0., 0.];
        blur(&mut values, 5, 1, 1);
        assert_eq!(values, [0., 3., 3., 3., 0.]);
    }

    #[test]
    fn the_radius_follows_the_fit_views_long_edge_with_a_floor_and_is_fixed_on_the_crop() {
        assert_eq!(radius(View::Fit, 4000, 3000), 20);
        assert_eq!(radius(View::Fit, 1000, 2400), 12);
        assert_eq!(radius(View::Fit, 300, 200), FIT_RADIUS_MIN);
        assert_eq!(radius(View::Crop, 1024, 1024), CROP_RADIUS);
        assert_eq!(radius(View::Crop, 64, 32), CROP_RADIUS);
    }

    #[test]
    fn tiny_images_do_not_panic() {
        assert_eq!(mask(&gray(1, 1, |_, _| 0), 1, 1, 12).len(), 4);
        assert_eq!(mask(&gray(2, 2, |x, _| x as u8 * 255), 2, 2, 12).len(), 16);
        assert_eq!(mask(&gray(3, 3, |x, _| x as u8 * 120), 3, 3, 12).len(), 36);
        assert!(mask(&[], 0, 0, 3).is_empty());
    }
}
