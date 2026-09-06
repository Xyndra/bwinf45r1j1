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
    if span.0 <= span.1 {
        span.0 + EPS < (*angle) && *angle < span.1 - EPS
    } else {
        // wrapping span: inside if beyond start OR before end
        span.0 + EPS < (*angle) || *angle < span.1 - EPS
    }
}

pub fn compute_angles(segments: Segments) -> Vec<f64> {
    let mut angles: Vec<f64> = vec![];
    // collect and check between all relevant points
    let mut relevant: Vec<f64> = vec![];
    for (start, end) in segments.iter() {
        for &a in [start, end].iter() {
            relevant.push((*a).rem_euclid(TAU));
            relevant.push(((*a) + PI).rem_euclid(TAU));
        }
    }
    relevant.sort_by(|a, b| a.partial_cmp(b).unwrap());
    relevant.dedup();
    for i in 0..relevant.len() {
        let cur = relevant[i];
        let nxt = relevant[(i + 1) % relevant.len()];
        let mid = (cur + nxt) / 2.0;
        let mid_norm = mid.rem_euclid(PI);
        let opp_mid_norm = mid_norm - PI;
        if segments.iter().any(|s| angle_in_span(s, &mid_norm))
            && segments.iter().any(|s| angle_in_span(s, &opp_mid_norm))
        {
            if mid == mid_norm {
                angles.push(mid_norm);
            } else {
                angles.push(opp_mid_norm);
            }
        }
    }
    // duplicates could be removed here, but that would probably
    // slow down the program more than it will later speed it up
    angles
}

pub fn verify_angle(angle: f64, segments_a: &Segments, segments_b: &Segments) -> bool {
    // check if either side is always > angle or < angle - PI
    let opp = (angle + TAU).rem_euclid(TAU) - PI;
    let span_in = if opp < angle {
        (opp, angle)
    } else {
        (angle, opp)
    };
    let mut side_a_in = false;
    let mut side_b_in = false;
    for (start, end) in segments_a {
        if angle_in_span(&span_in, start) && angle_in_span(&span_in, end) {
            side_a_in = true;
            break;
        }
    }
    for (start, end) in segments_b {
        if angle_in_span(&span_in, start) && angle_in_span(&span_in, end) {
            side_b_in = true;
            break;
        }
    }

    return side_a_in ^ side_b_in;
}
