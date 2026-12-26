//! Outlines cut into axis-aligned boxes, for games whose collision is boxes.

use lightmath::geom::{Aabb2, Vec2};

/// `outline` cut into axis-aligned boxes: rows `step` deep, each row's
/// spans taken across its middle, and a row merged into the box above
/// when its span matches to within `snap`. A rectangle along the axes
/// comes out as one box.
pub fn boxes(outline: &[Vec2], step: f32, snap: f32) -> Vec<Aabb2> {
    let (lo, hi) = outline.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
        (lo.min(p.y), hi.max(p.y))
    });
    if outline.len() < 3 || !(hi - lo).is_finite() || step <= 0.0 {
        return Vec::new();
    }
    let rows = ((hi - lo) / step).ceil().clamp(1.0, 4096.0) as usize;
    let depth = (hi - lo) / rows as f32;
    let round = |v: f32| (v / snap).round() * snap;
    let mut done: Vec<Aabb2> = Vec::new();
    // Boxes still open at the row above, by span.
    let mut open: Vec<Aabb2> = Vec::new();
    for row in 0..rows {
        let (y0, y1) = (lo + row as f32 * depth, lo + (row + 1) as f32 * depth);
        let y = (y0 + y1) / 2.0;
        let mut xs: Vec<f32> = outline
            .iter()
            .zip(outline.iter().cycle().skip(1))
            .filter(|(a, b)| (a.y <= y) != (b.y <= y))
            .map(|(a, b)| round(a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x)))
            .collect();
        xs.sort_by(f32::total_cmp);
        let mut next = Vec::new();
        for &[x0, x1] in xs.as_chunks::<2>().0 {
            if x1 - x0 < snap {
                continue;
            }
            match open.iter().position(|b| {
                (b.min.x - x0).abs() < snap * 0.5 && (b.max.x - x1).abs() < snap * 0.5
            }) {
                Some(i) => {
                    let mut b = open.swap_remove(i);
                    b.max.y = y1;
                    next.push(b);
                }
                None => next.push(Aabb2 {
                    min: Vec2::new(x0, y0),
                    max: Vec2::new(x1, y1),
                }),
            }
        }
        done.append(&mut open);
        open = next;
    }
    done.append(&mut open);
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rectangle_along_the_axes_is_one_box() {
        let rectangle = [
            Vec2::new(30.0, 30.0),
            Vec2::new(50.0, 30.0),
            Vec2::new(50.0, 60.0),
            Vec2::new(30.0, 60.0),
        ];
        let b = boxes(&rectangle, 1.0, 0.25);
        assert_eq!(
            b,
            vec![Aabb2 {
                min: Vec2::new(30.0, 30.0),
                max: Vec2::new(50.0, 60.0)
            }]
        );
    }

    #[test]
    fn an_l_is_two_boxes_and_a_slanted_one_covers_its_area() {
        let l = [
            Vec2::new(0.0, 0.0),
            Vec2::new(20.0, 0.0),
            Vec2::new(20.0, 10.0),
            Vec2::new(10.0, 10.0),
            Vec2::new(10.0, 30.0),
            Vec2::new(0.0, 30.0),
        ];
        assert_eq!(boxes(&l, 1.0, 0.25).len(), 2);

        // A diamond 20 across: area 200.
        let diamond = [
            Vec2::new(0.0, -10.0),
            Vec2::new(10.0, 0.0),
            Vec2::new(0.0, 10.0),
            Vec2::new(-10.0, 0.0),
        ];
        let b = boxes(&diamond, 1.0, 0.25);
        let area: f32 = b
            .iter()
            .map(|b| (b.max.x - b.min.x) * (b.max.y - b.min.y))
            .sum();
        assert!((area - 200.0).abs() < 8.0, "{area}");
        assert!(b.len() <= 20, "{}", b.len());
    }

    #[test]
    fn junk_outlines_cut_to_nothing() {
        assert!(boxes(&[], 1.0, 0.25).is_empty());
        assert!(boxes(&[Vec2::ZERO, Vec2::new(1.0, 1.0)], 1.0, 0.25).is_empty());
        let flat = [Vec2::ZERO, Vec2::new(5.0, 0.0), Vec2::new(9.0, 0.0)];
        assert!(boxes(&flat, 1.0, 0.25).is_empty());
    }
}
