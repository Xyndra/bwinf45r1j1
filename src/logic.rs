use std::f64::consts::{PI, TAU};

use crate::reader::InputTopping;

pub struct PolarTopping(Vec<(f64, f64)>); // (r, theta)

pub fn to_polar(toppings: Vec<InputTopping>) -> Vec<PolarTopping> {
    toppings
        .iter()
        .map(|topping| {
            PolarTopping(
                topping
                    .iter()
                    .map(|(x, y)| {
                        let r = (x.powi(2) + y.powi(2)).sqrt();
                        let theta = y.atan2(*x);
                        (r, theta)
                    })
                    .collect(),
            )
        })
        .collect()
}

pub type Span = (f64, f64); // (start, end) in CCW order
pub type Segments = Vec<Span>;

pub fn compute_segments(toppings: Vec<PolarTopping>) -> Segments {
    let mut segments = vec![];
    for topping in toppings {
        let mut sorted_topping = topping.0.clone();
        sorted_topping.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap()); // Sort by theta
        // ToDo: double check span is < 180° via point in convex hull
        let mut low_theta = sorted_topping.first().unwrap().1;
        let mut high_theta = sorted_topping.last().unwrap().1;
        if high_theta - low_theta > PI {
            let negs = sorted_topping.iter().filter(|a| a.1.is_sign_negative());
            low_theta = negs.last().unwrap().1;
            let mut poss = sorted_topping.iter().filter(|a| a.1.is_sign_positive());
            high_theta = poss.next().unwrap().1;
            segments.push((high_theta, low_theta));
        } else {
            segments.push((low_theta, high_theta));
        }
    }
    segments
}

const EPS: f64 = 1e-9;
pub fn compute_free(segments_a: Segments, segments_b: Segments) -> Segments {
    // split wrapping spans (start > end) into [start, PI] and [-PI, end].
    let mut blocked: Vec<(f64, f64)> = Vec::new();
    for &(start, end) in segments_a.iter().chain(segments_b.iter()) {
        let len = (end - start).rem_euclid(TAU);
        if len < EPS || len > TAU - EPS {
            continue; // sanity check
        }
        if start <= end {
            blocked.push((start, end));
        } else {
            blocked.push((start, PI));
            blocked.push((-PI, end));
        }
    }

    // merge blocked
    blocked.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (start, end) in blocked {
        if let Some(last) = merged.last_mut() {
            if start <= last.1 + EPS {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }

    // find the free intervals
    let mut free: Vec<(f64, f64)> = Vec::new();
    let mut current_pos = -PI;
    for &(start, end) in &merged {
        if start > current_pos + EPS {
            free.push((current_pos, start));
        }
        current_pos = end;
    }
    if PI > current_pos + EPS {
        free.push((current_pos, PI));
    }

    free
}

fn angle_in_span(span: &Span, angle: &f64) -> bool {
    span.0 + EPS < (*angle) && *angle < span.1 - EPS
}

// Circular midpoint of two nearby angles (seam-aware).
fn mid_angle(a: f64, b: f64) -> f64 {
    let m = (a + b) / 2.0;
    if (a - b).abs() > PI {
        (m + TAU).rem_euclid(TAU) - PI
    } else {
        m
    }
}

pub fn compute_angles(segments: Segments) -> Vec<f64> {
    let mut angles: Vec<f64> = vec![];
    for (start, end) in segments.iter() {
        // check if any segment contains it's oposite
        // (=> +PI wrapped around)
        let angle_1 = (start + TAU).rem_euclid(TAU) - PI;
        let angle_2 = (end + TAU).rem_euclid(TAU) - PI;
        for segment in segments.iter() {
            let a1_in = angle_in_span(segment, &angle_1);
            let a2_in = angle_in_span(segment, &angle_2);
            if a1_in && a2_in {
                angles.push(mid_angle(angle_1, angle_2));
            } else if a1_in {
                angles.push(mid_angle(angle_1, segment.1));
            } else if a2_in {
                angles.push(mid_angle(segment.0, angle_2));
            }
        }
    }
    // duplicates could be removed here, but that would probably
    // slow down the program more than it will later speed it up
    angles
}

pub fn verify_angle(angle: f64, segments_a: &Segments, segments_b: &Segments) -> bool {
    // check if either side is always > angle or < angle - PI
    let span_out_1 = (-PI, angle - PI);
    let span_out_2 = (angle, PI);
    let mut side_a_out = false;
    let mut side_b_out = false;
    for (start, end) in segments_a {
        if (angle_in_span(&span_out_1, start) || angle_in_span(&span_out_2, start))
            && (angle_in_span(&span_out_1, end) || angle_in_span(&span_out_2, end))
        {
            side_a_out = true;
            break;
        }
    }
    for (start, end) in segments_b {
        if (angle_in_span(&span_out_1, start) || angle_in_span(&span_out_2, start))
            && (angle_in_span(&span_out_1, end) || angle_in_span(&span_out_2, end))
        {
            side_b_out = true;
            break;
        }
    }

    return side_a_out ^ side_b_out;
}
