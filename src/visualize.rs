//! Rust reimplementation of `visualize.typ` using the
//! [`dgs`](https://crates.io/crates/dgs/0.1.0) crate (v0.1.0).
//!
//! The old pipeline piped `cargo run` stdout (`output.txt`) into Typst's
//! `@preview/dgs:0.0.1` (`dgs-canvas`, `dgs-circle`, `dgs-polygon`, …) and
//! normalized every topping onto the **unit circle** (dividing by the largest
//! vertex norm `max-n`). The pizza radius from line 1 of the input file was
//! ignored (`reader.rs` even said "the radius is irrelevant").
//!
//! This module keeps the same picture — pizza disc, angle-span sectors for
//! both topping sorts plus the free spans, cut-candidate rays, topping
//! polygons — but works on the **true coordinates** and additionally takes
//! the pizza radius (plus the topping polygons, i.e. the "etc."):
//!
//! Typst → Rust (`dgs` 0.1.0) mapping:
//!
//! | `visualize.typ`                              | here                                  |
//! |----------------------------------------------|---------------------------------------|
//! | `dgs-canvas(x1:-1.25 …)`                     | `Scene::new(Viewport::new(±half …))` with `half = 1.25 * radius` |
//! | `dgs-circle((0,0), 1)` (normalized)          | `circle((0,0), pizza_radius)` (true size) |
//! | `dgs-point("C", 0, 0)`                       | `point("C", 0.0, 0.0)`                |
//! | `dgs-point` + `dgs-arc(center:(0,0), a, b)`  | `point_at` dots + `semicircle(a, b)` with center `(0,0)`, dir CCW, translucent `fill` (renders as a pie wedge) |
//! | `dgs-line((0,0), ray)`                       | `line((0,0), ray)`                    |
//! | `dgs-polygon(..pts)`                         | `polygon(vec![PointRef…])`            |
//! | sector colors red / blue / green, cuts yellow | same colors, incl. `#rrggbbaa` fills |
//!
//! Angles in `logic.rs` are radians in `[-PI, PI]`; `dgs::semicircle` takes
//! care of wrap-around spans via its CCW modular normalisation, so wrapping
//! spans (`start > end`) are passed through unchanged, exactly like the
//! Typst version did with `direction: "CCW"`.

use std::io;
use std::path::Path;

use dgs::{PointRef, Scene, SemicircleDir, Viewport};
use dgs::{circle, color, line, point, point_at, polygon, semicircle};

use crate::reader::InputTopping;

/// Canvas pixel size (square). The old Typst canvas was 400pt; 800px gives
/// crisp PNGs at scale 1.0.
pub const CANVAS_PX: f64 = 800.0;
/// Viewport extends to `1.25 * radius`, mirroring the old `±1.25` canvas on
/// the unit circle.
pub const VIEWPORT_PAD: f64 = 1.25;
/// PNG rasterization scale used by [`export_png`].
pub const PNG_SCALE: f64 = 2.0;

/// Half-extent of the square viewport: `1.25 * pizza_radius`, widened just
/// enough to still contain every topping vertex (and at least `1.0`) so
/// out-of-pizza vertices stay visible instead of being clipped.
fn viewport_half(
    pizza_radius: f64,
    toppings_a: &[InputTopping],
    toppings_b: &[InputTopping],
) -> f64 {
    let mut max_n = 1.0f64;
    if pizza_radius.is_finite() && pizza_radius > 0.0 {
        max_n = max_n.max(pizza_radius);
    }
    for topping in toppings_a.iter().chain(toppings_b.iter()) {
        for &(x, y) in topping {
            let n = (x * x + y * y).sqrt();
            if n.is_finite() {
                max_n = max_n.max(n);
            }
        }
    }
    let base = if pizza_radius.is_finite() && pizza_radius > 0.0 {
        pizza_radius * VIEWPORT_PAD
    } else {
        max_n * VIEWPORT_PAD
    };
    base.max(max_n * 1.1).max(1.0)
}

/// Push one translucent angle-span wedge (sector) plus its two endpoint dots,
/// mirroring `sectors()` in `visualize.typ`.
fn push_sector(
    scene: Scene,
    span: (f64, f64),
    pizza_radius: f64,
    stroke: &str,
    fill: &str,
) -> Scene {
    if !span.0.is_finite() || !span.1.is_finite() {
        return scene;
    }
    let (ax, ay) = (pizza_radius * span.0.cos(), pizza_radius * span.0.sin());
    let (bx, by) = (pizza_radius * span.1.cos(), pizza_radius * span.1.sin());
    let scene = scene.push(
        semicircle((ax, ay), (bx, by))
            .with_center((0.0, 0.0))
            .with_dir(SemicircleDir::CounterClockwise)
            .with_color(color(stroke))
            .with_fill(color(fill)),
    );
    // Endpoint dots (the old `dgs-point(na/nb, …)` calls). Unnamed: the
    // Typst-side names were only point references.
    scene
        .push(point_at(ax, ay).with_color(color(stroke)))
        .push(point_at(bx, by).with_color(color(stroke)))
}

/// Push one cut-candidate ray from the centre to the canvas edge,
/// mirroring `cut-lines()` in `visualize.typ`.
fn push_cut_ray(scene: Scene, angle: f64, half: f64, stroke_color: &str, stroke: f64) -> Scene {
    if !angle.is_finite() {
        return scene;
    }
    let c = angle.cos();
    let s = angle.sin();
    let t = half / c.abs().max(s.abs()).max(1e-12);
    scene.push(
        line((0.0, 0.0), (t * c, t * s))
            .with_color(color(stroke_color))
            .with_stroke(stroke),
    )
}

/// Push one topping polygon, mirroring `polys()` in `visualize.typ`.
fn push_topping(scene: Scene, topping: &InputTopping, stroke: &str, fill: &str) -> Scene {
    if topping.is_empty() {
        return scene;
    }
    let pts: Vec<PointRef> = topping
        .iter()
        .filter(|&&(x, y)| x.is_finite() && y.is_finite())
        .map(|&(x, y)| PointRef::from((x, y)))
        .collect();
    if pts.is_empty() {
        return scene;
    }
    scene.push(
        polygon(pts)
            .with_color(color(stroke))
            .with_fill(color(fill)),
    )
}

/// Build the [`Scene`] for the given pizza.
///
/// * `pizza_radius` — true radius from line 1 of the input (the data the old
///   visualizer threw away); drives the pizza disc, the sector radii and the
///   viewport. Non-finite / non-positive values fall back to a
///   topping-bounding viewport and skip the disc.
/// * `toppings_a` / `toppings_b` — cartesian topping polygons.
/// * `segments_a` / `segments_b` — occupied angle spans (radians).
/// * `free` — free angle spans (radians).
/// * `cuts` — candidate cut angles (radians), drawn as thin yellow rays.
/// * `solution` — verified cut angle (radians), drawn additionally as a thick
///   orange diameter (both directions); `None` draws no highlight.
#[allow(clippy::too_many_arguments)]
pub fn build_scene(
    pizza_radius: f64,
    toppings_a: &[InputTopping],
    toppings_b: &[InputTopping],
    segments_a: &[(f64, f64)],
    segments_b: &[(f64, f64)],
    free: &[(f64, f64)],
    cuts: &[f64],
    solution: Option<f64>,
) -> Scene {
    let radius_ok = pizza_radius.is_finite() && pizza_radius > 0.0;
    let r = if radius_ok { pizza_radius } else { 1.0 };
    let half = viewport_half(pizza_radius, toppings_a, toppings_b);

    let mut scene = Scene::new(Viewport::new(
        -half, -half, half, half, CANVAS_PX, CANVAS_PX,
    ))
    .grid(true)
    .axes(true);

    // Same layering as `visualize.typ`: A sectors, B sectors, free
    // sectors (translucent fills, so the order barely matters).
    for &span in segments_a {
        scene = push_sector(scene, span, r, "red", "#ff000055");
    }
    for &span in segments_b {
        scene = push_sector(scene, span, r, "blue", "#0000ff55");
    }
    for &span in free {
        scene = push_sector(scene, span, r, "green", "#00ff0055");
    }

    // Pizza disc in true size (old: unit circle after max-n normalisation).
    if radius_ok {
        scene = scene.push(circle((0.0, 0.0), pizza_radius));
    }

    // Candidate cuts as rays (same as `cut-lines()` in visualize.typ).
    for &angle in cuts {
        scene = push_cut_ray(scene, angle, half, "yellow", 1.0);
    }

    // Verified solution as a full diameter on top, so it stands out from
    // the candidate rays.
    if let Some(angle) = solution.filter(|a| a.is_finite()) {
        let c = angle.cos();
        let s = angle.sin();
        let t = half / c.abs().max(s.abs()).max(1e-12);
        scene = scene.push(
            line((-t * c, -t * s), (t * c, t * s))
                .with_color(color("orange"))
                .with_stroke(3.0),
        );
    }

    // Topping polygons on top (same order as visualize.typ).
    for topping in toppings_a {
        scene = push_topping(scene, topping, "red", "#ff000033");
    }
    for topping in toppings_b {
        scene = push_topping(scene, topping, "blue", "#0000ff33");
    }

    // Centre point last so it stays visible above the translucent fills
    // (visualize.typ drew it below the sectors; drawing it last is the same
    // dot, just never hidden).
    scene.push(point("C", 0.0, 0.0).with_color(color("yellow")))
}

/// Write `scene` as PNG (rasterized at `scale`× canvas size) to `path`.
pub fn save_png(scene: &Scene, path: impl AsRef<Path>, scale: f64) -> io::Result<()> {
    let bytes = scene.to_png(scale).map_err(io::Error::other)?;
    std::fs::write(path, bytes)
}

/// Build the scene (see [`build_scene`]) and export it as PNG
/// (rasterized at [`PNG_SCALE`]) to `visualisierung.png` in the same
/// directory as the input file. Returns the path written.
///
/// This is the single call `main` makes; everything the old Typst
/// visualizer dropped — the pizza radius above all — is a parameter.
#[allow(clippy::too_many_arguments)]
pub fn export_png(
    input_path: &str,
    pizza_radius: f64,
    toppings_a: &[InputTopping],
    toppings_b: &[InputTopping],
    segments_a: &[(f64, f64)],
    segments_b: &[(f64, f64)],
    free: &[(f64, f64)],
    cuts: &[f64],
    solution: Option<f64>,
) -> io::Result<()> {
    let scene = build_scene(
        pizza_radius,
        toppings_a,
        toppings_b,
        segments_a,
        segments_b,
        free,
        cuts,
        solution,
    );
    let out = input_path.replace(".txt", ".png");
    save_png(&scene, &out, PNG_SCALE)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_toppings() -> (Vec<InputTopping>, Vec<InputTopping>) {
        // halb00.txt (radius 15) from the task description.
        let a = vec![vec![(5.0, 10.0), (1.0, 6.0), (4.0, 0.0), (7.0, 6.0)]];
        let b = vec![
            vec![(-1.5, -6.0), (0.0, -10.0), (2.0, -6.0)],
            vec![
                (-11.0, 6.0),
                (-13.0, -4.0),
                (-7.0, -10.0),
                (-3.0, -4.0),
                (-3.0, 2.0),
            ],
        ];
        (a, b)
    }

    #[test]
    fn scene_renders_svg_with_true_radius_disc() {
        let (a, b) = sample_toppings();
        let scene = build_scene(15.0, &a, &b, &vec![], &vec![], &vec![], &[], None);
        let svg = scene.to_svg();
        assert!(svg.starts_with("<svg"));
        // Pizza disc + centre dot render as <circle> elements.
        assert!(svg.contains("<circle"));
        // Topping polygons render as paths.
        assert!(svg.contains("<path"));
    }

    #[test]
    fn sectors_cuts_and_solution_render() {
        let (a, b) = sample_toppings();
        let scene = build_scene(
            15.0,
            &a,
            &b,
            &[(-0.5, 0.5)],
            &[(1.0, 2.0)],
            &[(2.5, 3.0)],
            &[5.41],
            Some(5.41),
        );
        let svg = scene.to_svg();
        assert!(svg.starts_with("<svg"));
        // Wedges, polygons and cut lines all render as paths/lines.
        assert!(svg.contains("<path"));
        assert!(svg.contains("<line"));
    }

    #[test]
    fn invalid_radius_falls_back_to_topping_viewport() {
        let (a, b) = sample_toppings();
        let scene = build_scene(f64::NAN, &a, &b, &vec![], &vec![], &vec![], &[], None);
        let svg = scene.to_svg();
        assert!(svg.starts_with("<svg"));
    }
}
