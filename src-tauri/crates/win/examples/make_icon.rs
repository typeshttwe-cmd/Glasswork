//! Renders the Glasswork app icon (1024x1024 PNG) procedurally:
//! a squircle with a deep glass gradient, a black "island" pill and a
//! frosted dock with four tiles. `cargo run --example make_icon -- out.png`

fn smooth(edge: f32, d: f32) -> f32 {
    // Coverage for a signed distance d (negative inside), 1px AA.
    (0.5 - d / edge).clamp(0.0, 1.0)
}

fn rrect(px: f32, py: f32, cx: f32, cy: f32, hw: f32, hh: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - hw + r;
    let qy = (py - cy).abs() - hh + r;
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}

fn squircle(px: f32, py: f32, c: f32, a: f32) -> f32 {
    let n = 5.0f32;
    let x = ((px - c) / a).abs();
    let y = ((py - c) / a).abs();
    ((x.powf(n) + y.powf(n)).powf(1.0 / n) - 1.0) * a
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn over(dst: &mut [f32; 4], src: [f32; 3], a: f32) {
    let a = a.clamp(0.0, 1.0);
    for i in 0..3 {
        dst[i] = dst[i] * (1.0 - a) + src[i] * a;
    }
    dst[3] = dst[3] + a * (1.0 - dst[3]);
}

fn hex(h: u32) -> [f32; 3] {
    [
        ((h >> 16) & 255) as f32 / 255.0,
        ((h >> 8) & 255) as f32 / 255.0,
        (h & 255) as f32 / 255.0,
    ]
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "icon.png".into());
    let s = 1024usize;
    let mut px = vec![0u8; s * s * 4];
    let c = 512.0f32;
    let a = 412.0f32;
    let top = hex(0x7dd3fc);
    let mid = hex(0x6366f1);
    let bot = hex(0x7c3aed);
    let tiles = [hex(0xff9f0a), hex(0x34c759), hex(0x0a84ff), hex(0xff375f)];
    for y in 0..s {
        for x in 0..s {
            let mut acc = [0.0f32; 4];
            // 2x2 supersampling.
            for sy in 0..2 {
                for sx in 0..2 {
                    let fx = x as f32 + 0.25 + sx as f32 * 0.5;
                    let fy = y as f32 + 0.25 + sy as f32 * 0.5;
                    let mut p = [0.0f32; 4];
                    let body = smooth(1.0, squircle(fx, fy, c, a));
                    if body > 0.0 {
                        let t = ((fy - (c - a)) / (2.0 * a)).clamp(0.0, 1.0);
                        let mut col = if t < 0.55 {
                            mix(top, mid, t / 0.55)
                        } else {
                            mix(mid, bot, (t - 0.55) / 0.45)
                        };
                        // Soft glow from the upper left.
                        let gx = (fx - 330.0) / 520.0;
                        let gy = (fy - 260.0) / 520.0;
                        let glow = (1.0 - (gx * gx + gy * gy).sqrt()).clamp(0.0, 1.0);
                        col = mix(col, [1.0, 1.0, 1.0], glow * 0.28);
                        over(&mut p, col, body);
                        // Glass sheen on the top half.
                        let sheen = (1.0 - (fy - (c - a)) / (a * 0.95)).clamp(0.0, 1.0);
                        over(&mut p, [1.0, 1.0, 1.0], body * sheen * sheen * 0.22);
                        // Inner rim light.
                        let d = squircle(fx, fy, c, a);
                        let rim = (1.0 - ((d + 6.0).abs() / 4.0)).clamp(0.0, 1.0);
                        over(&mut p, [1.0, 1.0, 1.0], rim * 0.35 * (1.0 - t * 0.7));

                        // Island pill.
                        let isl = smooth(1.0, rrect(fx, fy, c, 318.0, 190.0, 50.0, 50.0));
                        over(&mut p, hex(0x0b0b0f), isl * 0.94);
                        let cam = smooth(
                            1.0,
                            ((fx - 640.0).powi(2) + (fy - 318.0).powi(2)).sqrt() - 18.0,
                        );
                        over(&mut p, hex(0x1f2a44), cam * isl);
                        let wave = smooth(1.0, rrect(fx, fy, 420.0, 318.0, 34.0, 18.0, 18.0));
                        over(&mut p, hex(0x34c759), wave * isl * 0.9);

                        // Dock plate.
                        let dock = rrect(fx, fy, c, 690.0, 300.0, 92.0, 52.0);
                        let dk = smooth(1.0, dock);
                        over(&mut p, [1.0, 1.0, 1.0], dk * 0.30);
                        let edge = (1.0 - ((dock + 2.0).abs() / 2.5)).clamp(0.0, 1.0);
                        over(&mut p, [1.0, 1.0, 1.0], edge * 0.6);
                        for (i, tc) in tiles.iter().enumerate() {
                            let tx = c - 201.0 + i as f32 * 134.0;
                            let td = rrect(fx, fy, tx, 690.0, 52.0, 52.0, 22.0);
                            let tcov = smooth(1.0, td);
                            let tt = ((fy - 638.0) / 104.0).clamp(0.0, 1.0);
                            let tcol = mix(mix(*tc, [1.0, 1.0, 1.0], 0.25), *tc, tt);
                            over(&mut p, tcol, tcov);
                        }
                        // Running dot.
                        let dot = smooth(
                            1.0,
                            ((fx - (c - 201.0)).powi(2) + (fy - 762.0).powi(2)).sqrt() - 7.0,
                        );
                        over(&mut p, [1.0, 1.0, 1.0], dot * 0.9);
                    }
                    for i in 0..4 {
                        acc[i] += p[i] * 0.25;
                    }
                }
            }
            let o = (y * s + x) * 4;
            let alpha = acc[3];
            for i in 0..3 {
                let v = if alpha > 0.0 { acc[i] / alpha } else { 0.0 };
                px[o + i] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            px[o + 3] = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
    let png = glasswork_win::encode_png(s as u32, s as u32, &px).expect("png");
    std::fs::write(&out, png).expect("write");
    println!("wrote {out}");
}
