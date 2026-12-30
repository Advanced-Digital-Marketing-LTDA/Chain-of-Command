use simulation::*;
use std::io::Write;
use std::time::Instant;
fn main() {
    let t = Instant::now();
    let i = Isthmus::get();
    println!("read {:?}", t.elapsed());
    let a: Vec<f32> = std::env::args()
        .skip(1)
        .map(|x| x.parse().unwrap())
        .collect();
    let (e, n, side, m) = (a[0], a[1], a[2], a[3]);
    let px = (side / m) as usize;
    let t = Instant::now();
    let mut o = Vec::new();
    for y in (0..px).rev() {
        for x in 0..px {
            let p = Point {
                east: e + (x as f32 + 0.5) * m,
                north: n + (y as f32 + 0.5) * m,
            };
            let c: [f32; 3] = match i.exactly(p) {
                Surface::River => [90., 140., 200.],
                Surface::Railway => [60., 60., 60.],
                Surface::Ground(g) => match g {
                    Ground::Open => [235., 238., 245.],
                    Ground::Woods => [150., 175., 155.],
                    Ground::Swamp => [170., 168., 138.],
                    Ground::Ice => [143., 184., 220.],
                    Ground::Road => [150., 80., 60.],
                    Ground::Village => [215., 190., 160.],
                },
            };
            let h = |q: Point| i.height(q);
            let s = (1.0
                + 3.0
                    * ((h(p)
                        - h(Point {
                            east: p.east - m,
                            ..p
                        }))
                        + (h(p)
                            - h(Point {
                                north: p.north + m,
                                ..p
                            })))
                    / m)
                .clamp(0.5, 1.2);
            for k in c {
                o.push((k * s).min(255.) as u8)
            }
        }
    }
    println!("{} px {:?}", px * px, t.elapsed());
    let c = Place {
        east: (e as i32) / 100 * 100,
        north: (n as i32) / 100 * 100,
    };
    let s = (side as i32) / 100 * 100;
    let mut dot = |p: Point, r: i32, c: [u8; 3]| {
        let x = ((p.east - e) / m) as i32;
        let y = px as i32 - 1 - ((p.north - n) / m) as i32;
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (x + dx, y + dy);
                if x >= 0 && y >= 0 && x < px as i32 && y < px as i32 {
                    let k = (y as usize * px + x as usize) * 3;
                    o[k..k + 3].copy_from_slice(&c);
                }
            }
        }
    };
    let t = Instant::now();
    let tr = i.trees(c, s.min(3000));
    println!("trees {} {:?}", tr.len(), t.elapsed());
    if side < 3000. {
        for t in tr {
            dot(
                Point {
                    east: -t.x,
                    north: t.z,
                },
                0,
                [40, 80, 50],
            );
        }
    }
    for h in i.houses(c, s) {
        dot(h, (6.0 / m) as i32, [120, 30, 30])
    }
    for p in i.strongpoints(c, s) {
        dot(p.at, (12. / m) as i32, [60, 20, 90]);
        dot(Isthmus::field(&p), 0, [200, 0, 0])
    }
    for b in i.bunkers(c, s) {
        dot(b.at, (8. / m) as i32, [0, 0, 0])
    }
    for t in i.trenches() {
        for l in t.windows(2) {
            let d = l[0].distance(l[1]);
            for k in 0..(d / m) as i32 {
                dot(l[0].towards(l[1], k as f32 * m / d), 0, [60, 20, 90])
            }
        }
    }
    if a.len() > 4 {
        let t = Instant::now();
        let w = i.way(
            Point {
                east: a[4],
                north: a[5],
            },
            Point {
                east: a[6],
                north: a[7],
            },
        );
        println!("way {} {:?}", w.len(), t.elapsed());
        let mut v = Walk::from(Point {
            east: a[4],
            north: a[5],
        });
        v.sets_out(w);
        let t = Instant::now();
        let mut s = 0;
        while !v.way().is_empty() && s < 200000 {
            v.marches(1.0);
            s += 1;
            dot(v.at(), (m > 5.) as i32, [255, 0, 0]);
        }
        println!("walked {} s to {:?} {:?}", s, v.at(), t.elapsed());
    }
    let mut f = std::fs::File::create("/tmp/work/look.ppm").unwrap();
    write!(f, "P6 {px} {px} 255\n").unwrap();
    f.write_all(&o).unwrap();
}
