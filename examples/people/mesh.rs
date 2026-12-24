//! A shape made a skin of triangles: by surface nets, then with the edges that
//! say least taken out (Garland and Heckbert's quadrics).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use engine::prelude::*;

use crate::sdf::v;

#[derive(Clone, Debug, Default)]
pub struct Skin {
    pub corners: Vec<Vec3>,
    pub faces: Vec<[u32; 3]>,
}

/// An edge to take out: what it costs, its corners and how often each has moved.
type Cut = (u64, u32, u32, u32, u32);

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    v(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}

pub fn unit(a: Vec3) -> Vec3 {
    let long = a.length();
    if long > 1e-9 { a * (1.0 / long) } else { v(0.0, 0.0, 1.0) }
}

/// The way out of a shape.
pub fn slope(shape: &dyn Fn(Vec3) -> f32, p: Vec3, step: f32) -> Vec3 {
    let d = |x: f32, y: f32, z: f32| shape(p + v(x, y, z)) - shape(p - v(x, y, z));
    unit(v(d(step, 0.0, 0.0), d(0.0, step, 0.0), d(0.0, 0.0, step)))
}

/// The skin of `shape` within a box, by cells of `cell` a side. The box is to hold
/// all of the shape, or the skin has a hole where it leaves.
pub fn skin(shape: &dyn Fn(Vec3) -> f32, low: Vec3, high: Vec3, cell: f32) -> Skin {
    let count = |a: f32, b: f32| ((b - a) / cell).ceil() as usize + 2;
    let (nx, ny, nz) = (count(low.x, high.x), count(low.y, high.y), count(low.z, high.z));
    let place = |x: usize, y: usize, z: usize| low + v(x as f32, y as f32, z as f32) * cell;
    let id = |x: usize, y: usize, z: usize| (z * ny + y) * nx + x;
    let mut field = vec![0.0f32; nx * ny * nz];
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                field[id(x, y, z)] = shape(place(x, y, z));
            }
        }
    }
    let mut out = Skin::default();
    let mut corner = vec![u32::MAX; nx * ny * nz];
    for z in 0..nz - 1 {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let at = |k: usize| (x + (k & 1), y + (k >> 1 & 1), z + (k >> 2));
                let of = |k: usize| {
                    let (x, y, z) = at(k);
                    field[id(x, y, z)]
                };
                let (mut sum, mut crossings) = (Vec3::ZERO, 0.0);
                for a in 0..8usize {
                    for bit in [1, 2, 4] {
                        let b = a | bit;
                        if a & bit != 0 || (of(a) < 0.0) == (of(b) < 0.0) {
                            continue;
                        }
                        let t = of(a) / (of(a) - of(b));
                        let (p, q) = (at(a), at(b));
                        let (p, q) = (place(p.0, p.1, p.2), place(q.0, q.1, q.2));
                        sum = sum + p + (q - p) * t;
                        crossings += 1.0;
                    }
                }
                if crossings > 0.0 {
                    // Onto the shape itself, which rounds nothing off.
                    let mut p = sum * (1.0 / crossings);
                    for _ in 0..2 {
                        let d = shape(p).clamp(-cell * 0.4, cell * 0.4);
                        p = p - slope(shape, p, cell * 0.2) * d;
                    }
                    corner[id(x, y, z)] = out.corners.len() as u32;
                    out.corners.push(p);
                }
            }
        }
    }
    for z in 1..nz - 1 {
        for y in 1..ny - 1 {
            for x in 1..nx - 1 {
                let here = field[id(x, y, z)] < 0.0;
                let mut quad = |over: bool, c: [usize; 4]| {
                    if here == over {
                        return;
                    }
                    let [a, b, c, d] = c.map(|at| corner[at]);
                    let [a, b, c, d] = if here { [a, b, c, d] } else { [d, c, b, a] };
                    out.faces.push([a, b, c]);
                    out.faces.push([a, c, d]);
                };
                quad(field[id(x + 1, y, z)] < 0.0, [
                    id(x, y - 1, z - 1), id(x, y, z - 1), id(x, y, z), id(x, y - 1, z),
                ]);
                quad(field[id(x, y + 1, z)] < 0.0, [
                    id(x - 1, y, z - 1), id(x - 1, y, z), id(x, y, z), id(x, y, z - 1),
                ]);
                quad(field[id(x, y, z + 1)] < 0.0, [
                    id(x - 1, y - 1, z), id(x, y - 1, z), id(x, y, z), id(x - 1, y, z),
                ]);
            }
        }
    }
    out
}

/// How far from a set of planes a place is, squared and summed: the upper half of
/// a 4 by 4.
#[derive(Clone, Copy, Default)]
struct Quadric([f64; 10]);

impl Quadric {
    fn plane(n: Vec3, at: Vec3, weight: f64) -> Quadric {
        let [a, b, c] = [n.x, n.y, n.z].map(f64::from);
        let d = -(a * f64::from(at.x) + b * f64::from(at.y) + c * f64::from(at.z));
        Quadric([a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d].map(|q| q * weight))
    }

    fn plus(self, o: Quadric) -> Quadric {
        Quadric(std::array::from_fn(|k| self.0[k] + o.0[k]))
    }

    fn at(&self, p: Vec3) -> f64 {
        let [x, y, z] = [p.x, p.y, p.z].map(f64::from);
        let q = &self.0;
        q[0] * x * x + 2.0 * q[1] * x * y + 2.0 * q[2] * x * z + 2.0 * q[3] * x + q[4] * y * y
            + 2.0 * q[5] * y * z + 2.0 * q[6] * y + q[7] * z * z + 2.0 * q[8] * z + q[9]
    }
}

/// `skin` with edges taken out until `most` faces are left, the ones that change
/// it least first. `keep` is how much more a change costs at a place, 1 for none.
pub fn simplify(skin: &Skin, most: usize, keep: &dyn Fn(Vec3) -> f32) -> Skin {
    let mut places = skin.corners.clone();
    let mut faces = skin.faces.clone();
    let mut alive = vec![true; faces.len()];
    let mut of: Vec<Vec<u32>> = vec![Vec::new(); places.len()];
    let mut quadrics = vec![Quadric::default(); places.len()];
    for (at, face) in faces.iter().enumerate() {
        let [a, b, c] = face.map(|k| places[k as usize]);
        let n = cross(b - a, c - a);
        let middle = (a + b + c) * (1.0 / 3.0);
        let weight = f64::from(n.length()) * f64::from(keep(middle));
        let q = Quadric::plane(unit(n), a, weight);
        for &k in face {
            of[k as usize].push(at as u32);
            quadrics[k as usize] = quadrics[k as usize].plus(q);
        }
    }
    let mut stamps = vec![0u32; places.len()];
    let mut heap = BinaryHeap::<Reverse<Cut>>::new();
    let cost = |a: u32, b: u32, places: &[Vec3], quadrics: &[Quadric]| {
        let (p, q) = (places[a as usize], places[b as usize]);
        let sum = quadrics[a as usize].plus(quadrics[b as usize]);
        let tries = [p, q, (p + q) * 0.5];
        let best = tries.into_iter().min_by(|x, y| sum.at(*x).total_cmp(&sum.at(*y)));
        let best = best.unwrap_or(p);
        // A little for its length, so flat parts get even faces.
        let long = f64::from((p - q).length());
        (sum.at(best).max(0.0) + 1e-5 * long * long * long, best)
    };
    let bits = |c: f64| (c.max(0.0)).to_bits();
    let push = |heap: &mut BinaryHeap<_>, a: u32, b: u32, places: &[Vec3], quadrics: &[Quadric], stamps: &[u32]| {
        let (a, b) = (a.min(b), a.max(b));
        let (c, _) = cost(a, b, places, quadrics);
        heap.push(Reverse((bits(c), a, b, stamps[a as usize], stamps[b as usize])));
    };
    for face in &faces {
        for (a, b) in [(face[0], face[1]), (face[1], face[2]), (face[2], face[0])] {
            if a < b {
                push(&mut heap, a, b, &places, &quadrics, &stamps);
            }
        }
    }
    let mut left = faces.len();
    while left > most {
        let Some(Reverse((_, a, b, sa, sb))) = heap.pop() else { break };
        if stamps[a as usize] != sa || stamps[b as usize] != sb {
            continue;
        }
        let ring = |k: u32, faces: &[[u32; 3]], alive: &[bool]| {
            let mut near: Vec<u32> = (of[k as usize].iter())
                .filter(|&&f| alive[f as usize])
                .flat_map(|&f| faces[f as usize])
                .filter(|&o| o != k)
                .collect();
            near.sort_unstable();
            near.dedup();
            near
        };
        let (ra, rb) = (ring(a, &faces, &alive), ring(b, &faces, &alive));
        // Two that share more than the two faces between them would pinch.
        if ra.iter().filter(|k| rb.binary_search(k).is_ok()).count() != 2 {
            continue;
        }
        let (_, to) = cost(a, b, &places, &quadrics);
        let flips = |k: u32, other: u32| {
            of[k as usize].iter().filter(|&&f| alive[f as usize]).any(|&f| {
                let face = faces[f as usize];
                if face.contains(&other) {
                    return false;
                }
                let tri_was = face.map(|c| places[c as usize]);
                let tri_now = face.map(|c| if c == k { to } else { places[c as usize] });
                let n = |t: [Vec3; 3]| cross(t[1] - t[0], t[2] - t[0]);
                let (was, now) = (n(tri_was), n(tri_now));
                let sides = |t: [Vec3; 3]| {
                    let long = |a: Vec3| a.dot(a);
                    long(t[1] - t[0]) + long(t[2] - t[1]) + long(t[0] - t[2])
                };
                // A sliver has no way of its own and is lit as a scratch.
                let thin = |n: Vec3, t: [Vec3; 3]| n.length() / sides(t).max(1e-9);
                let slim = thin(now, tri_now);
                now.length() < 1e-7
                    || unit(was).dot(unit(now)) < 0.55
                    || (slim < 0.09 && slim < thin(was, tri_was))
            })
        };
        if flips(a, b) || flips(b, a) {
            continue;
        }
        places[a as usize] = to;
        quadrics[a as usize] = quadrics[a as usize].plus(quadrics[b as usize]);
        let moved = std::mem::take(&mut of[b as usize]);
        for f in moved {
            if !alive[f as usize] {
                continue;
            }
            let face = &mut faces[f as usize];
            if face.contains(&a) {
                alive[f as usize] = false;
                left -= 1;
            } else {
                face.iter_mut().filter(|c| **c == b).for_each(|c| *c = a);
                of[a as usize].push(f);
            }
        }
        stamps[a as usize] += 1;
        stamps[b as usize] += 1;
        let near: Vec<u32> = ring_of(a, &of, &faces, &alive);
        for o in near {
            push(&mut heap, a, o, &places, &quadrics, &stamps);
        }
    }
    let mut out = Skin::default();
    let mut number = vec![u32::MAX; places.len()];
    for (face, _) in faces.iter().zip(&alive).filter(|(_, alive)| **alive) {
        out.faces.push(face.map(|k| {
            let slot = &mut number[k as usize];
            if *slot == u32::MAX {
                *slot = out.corners.len() as u32;
                out.corners.push(places[k as usize]);
            }
            *slot
        }));
    }
    out
}

fn ring_of(k: u32, of: &[Vec<u32>], faces: &[[u32; 3]], alive: &[bool]) -> Vec<u32> {
    let mut near: Vec<u32> = (of[k as usize].iter())
        .filter(|&&f| alive[f as usize])
        .flat_map(|&f| faces[f as usize])
        .filter(|&o| o != k)
        .collect();
    near.sort_unstable();
    near.dedup();
    near
}
