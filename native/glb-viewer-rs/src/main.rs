//! glb-viewer — lightweight native GLB/glTF viewer for Linux.
//! X11 window via minifb + CPU software rasterizer (zbuffer, flat Lambert shading).
//! No GPU/WebView/browser runtime; fast startup and tiny footprint.
//!
//! Controls: left drag orbit, right/middle drag pan, wheel zoom,
//! R reset, W wireframe, +/- zoom, Esc/Q quit.

use gltf::mesh::Mode;
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use std::env;
use std::f32::consts::PI;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::Command;
use std::time::Instant;

#[derive(Clone, Copy, Debug)]
struct Mat4([[f32; 4]; 4]);

impl Mat4 {
    fn identity() -> Self {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 {
            m[i][i] = 1.0;
        }
        Mat4(m)
    }
    /// glTF matrices are column-major: m[col][row].
    fn from_gltf(m: [[f32; 4]; 4]) -> Self {
        Mat4(m)
    }
    fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
        let mut c = [[0.0f32; 4]; 4];
        for col in 0..4 {
            for row in 0..4 {
                let mut s = 0.0;
                for k in 0..4 {
                    s += a.0[k][row] * b.0[col][k];
                }
                c[col][row] = s;
            }
        }
        Mat4(c)
    }
    fn point(&self, p: [f32; 3], w: f32) -> [f32; 3] {
        let m = &self.0;
        [
            m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0] * w,
            m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1] * w,
            m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2] * w,
        ]
    }
}

#[inline]
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline]
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
#[inline]
fn mul(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
#[inline]
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[inline]
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
#[inline]
fn norm(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}
#[inline]
fn normalize(a: [f32; 3]) -> [f32; 3] {
    let n = norm(a);
    if n > 1e-12 {
        [a[0] / n, a[1] / n, a[2] / n]
    } else {
        [0.0, 0.0, 0.0]
    }
}

#[derive(Clone, Copy)]
struct Tri {
    a: [f32; 3],
    b: [f32; 3],
    c: [f32; 3],
    rgb: [f32; 3],
}

struct Scene {
    tris: Vec<Tri>,
    bmin: [f32; 3],
    bmax: [f32; 3],
    vertices: usize,
    skipped_prims: usize,
}

impl Scene {
    fn center_radius(&self) -> ([f32; 3], f32) {
        let c = [
            (self.bmin[0] + self.bmax[0]) * 0.5,
            (self.bmin[1] + self.bmax[1]) * 0.5,
            (self.bmin[2] + self.bmax[2]) * 0.5,
        ];
        let r = (norm(sub(self.bmax, self.bmin)) * 0.5).max(1e-4);
        (c, r)
    }
}

fn load_scene<P: AsRef<Path>>(path: P) -> Result<Scene, Box<dyn std::error::Error>> {
    let (doc, buffers, _images) = gltf::import(path)?;
    let mut tris: Vec<Tri> = Vec::new();
    let mut bmin = [f32::INFINITY; 3];
    let mut bmax = [f32::NEG_INFINITY; 3];
    let mut vertices = 0usize;
    let mut skipped_prims = 0usize;

    let root = Mat4::identity();
    let scene = doc.default_scene().or_else(|| doc.scenes().next());
    if let Some(scene) = scene {
        for node in scene.nodes() {
            collect_node(
                &node,
                &root,
                &buffers,
                &mut tris,
                &mut bmin,
                &mut bmax,
                &mut vertices,
                &mut skipped_prims,
            );
        }
    } else {
        for node in doc.nodes() {
            collect_node(
                &node,
                &root,
                &buffers,
                &mut tris,
                &mut bmin,
                &mut bmax,
                &mut vertices,
                &mut skipped_prims,
            );
        }
    }
    if tris.is_empty() {
        return Err(
            "no triangle geometry found (supported: GLB/glTF TRIANGLES, STRIP, FAN)".into(),
        );
    }
    Ok(Scene {
        tris,
        bmin,
        bmax,
        vertices,
        skipped_prims,
    })
}

fn collect_node(
    node: &gltf::Node,
    parent: &Mat4,
    buffers: &[gltf::buffer::Data],
    tris: &mut Vec<Tri>,
    bmin: &mut [f32; 3],
    bmax: &mut [f32; 3],
    vertices: &mut usize,
    skipped: &mut usize,
) {
    let local = Mat4::from_gltf(node.transform().matrix());
    let world = Mat4::mul(parent, &local);
    if let Some(mesh) = node.mesh() {
        for prim in mesh.primitives() {
            let mode = prim.mode();
            if !matches!(
                mode,
                Mode::Triangles | Mode::TriangleStrip | Mode::TriangleFan
            ) {
                *skipped += 1;
                continue;
            }
            let reader = prim.reader(|buffer| Some(&buffers[buffer.index()]));
            let Some(pos_iter) = reader.read_positions() else {
                *skipped += 1;
                continue;
            };
            let positions: Vec<[f32; 3]> = pos_iter.collect();
            if positions.len() < 3 {
                *skipped += 1;
                continue;
            }
            let indices: Vec<u32> = match reader.read_indices() {
                Some(it) => it.into_u32().collect(),
                None => (0..positions.len() as u32).collect(),
            };
            let factor = prim.material().pbr_metallic_roughness().base_color_factor();
            let base = [factor[0], factor[1], factor[2]];
            let wpos: Vec<[f32; 3]> = positions.iter().map(|p| world.point(*p, 1.0)).collect();
            *vertices += wpos.len();
            for &p in &wpos {
                for k in 0..3 {
                    if p[k] < bmin[k] {
                        bmin[k] = p[k];
                    }
                    if p[k] > bmax[k] {
                        bmax[k] = p[k];
                    }
                }
            }
            let mut push = |ia: u32, ib: u32, ic: u32| {
                let (ia, ib, ic) = (ia as usize, ib as usize, ic as usize);
                if ia >= wpos.len() || ib >= wpos.len() || ic >= wpos.len() {
                    return;
                }
                let (a, b, c) = (wpos[ia], wpos[ib], wpos[ic]);
                let n = cross(sub(b, a), sub(c, a));
                if norm(n) < 1e-20 {
                    return;
                }
                let n = normalize(n);
                let light = normalize([0.35, 0.7, 0.55]);
                let shade = 0.28 + 0.72 * dot(n, light).abs();
                tris.push(Tri {
                    a,
                    b,
                    c,
                    rgb: [base[0] * shade, base[1] * shade, base[2] * shade],
                });
            };
            match mode {
                Mode::Triangles => {
                    for ch in indices.chunks_exact(3) {
                        push(ch[0], ch[1], ch[2]);
                    }
                }
                Mode::TriangleStrip => {
                    for i in 0..indices.len().saturating_sub(2) {
                        if i % 2 == 0 {
                            push(indices[i], indices[i + 1], indices[i + 2]);
                        } else {
                            push(indices[i], indices[i + 2], indices[i + 1]);
                        }
                    }
                }
                Mode::TriangleFan => {
                    for i in 1..indices.len().saturating_sub(1) {
                        push(indices[0], indices[i], indices[i + 1]);
                    }
                }
                _ => {}
            }
        }
    }
    for child in node.children() {
        collect_node(&child, &world, buffers, tris, bmin, bmax, vertices, skipped);
    }
}

#[derive(Clone)]
struct Camera {
    target: [f32; 3],
    yaw: f32,
    pitch: f32,
    dist: f32,
    radius: f32,
    fovy: f32,
}

impl Camera {
    fn from_scene(scene: &Scene) -> Self {
        let (c, r) = scene.center_radius();
        Camera {
            target: c,
            yaw: 0.55,
            pitch: 0.28,
            dist: r / (Self::FIXED_FOVY * 0.5).tan() * 1.15,
            radius: r,
            fovy: Self::FIXED_FOVY,
        }
    }
    const FIXED_FOVY: f32 = 45.0 * PI / 180.0;

    fn reset(&mut self, scene: &Scene) {
        let c = Camera::from_scene(scene);
        *self = c;
    }
    fn basis(&self) -> ([f32; 3], [f32; 3], [f32; 3], [f32; 3]) {
        let cp = self.pitch.cos();
        let pos = add(
            self.target,
            [
                cp * self.yaw.sin() * self.dist,
                self.pitch.sin() * self.dist,
                cp * self.yaw.cos() * self.dist,
            ],
        );
        let forward = normalize(sub(self.target, pos));
        let right = normalize(cross(forward, [0.0, 1.0, 0.0]));
        let up = cross(right, forward);
        (pos, forward, right, up)
    }
}

#[derive(Clone, Copy)]
struct ScreenVert {
    x: f32,
    y: f32,
    z: f32,
}

fn project(
    p: [f32; 3],
    pos: [f32; 3],
    f: [f32; 3],
    r: [f32; 3],
    u: [f32; 3],
    w: usize,
    h: usize,
    fovy: f32,
) -> Option<ScreenVert> {
    let rel = sub(p, pos);
    let x = dot(rel, r);
    let y = dot(rel, u);
    let z = dot(rel, f);
    if z <= 0.02 {
        return None;
    }
    let focal = 1.0 / (fovy * 0.5).tan();
    let aspect = w as f32 / h as f32;
    let nx = (x / z) * focal / aspect;
    let ny = (y / z) * focal;
    if !nx.is_finite() || !ny.is_finite() {
        return None;
    }
    Some(ScreenVert {
        x: (nx + 1.0) * 0.5 * w as f32,
        y: (1.0 - ny) * 0.5 * h as f32,
        z,
    })
}

fn render(
    scene: &Scene,
    cam: &Camera,
    w: usize,
    h: usize,
    wireframe: bool,
    fb: &mut [u32],
    zbuf: &mut [f32],
) {
    fb.fill(0x0010151c);
    zbuf.fill(f32::INFINITY);
    let (pos, f, r, u) = cam.basis();
    let mut verts: Vec<Option<ScreenVert>> = Vec::with_capacity(scene.tris.len() * 3);
    for t in &scene.tris {
        verts.push(project(t.a, pos, f, r, u, w, h, cam.fovy));
        verts.push(project(t.b, pos, f, r, u, w, h, cam.fovy));
        verts.push(project(t.c, pos, f, r, u, w, h, cam.fovy));
    }
    for (i, t) in scene.tris.iter().enumerate() {
        let (Some(a), Some(b), Some(c)) = (verts[i * 3], verts[i * 3 + 1], verts[i * 3 + 2]) else {
            continue;
        };
        let minx = a.x.min(b.x).min(c.x).floor().max(0.0) as i64;
        let maxx = a.x.max(b.x).max(c.x).ceil().min((w - 1) as f32) as i64;
        let miny = a.y.min(b.y).min(c.y).floor().max(0.0) as i64;
        let maxy = a.y.max(b.y).max(c.y).ceil().min((h - 1) as f32) as i64;
        if minx > maxx || miny > maxy {
            continue;
        }
        let denom = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
        if denom.abs() < 1e-7 {
            continue;
        }
        let col = pack(t.rgb);
        let inv_denom = 1.0 / denom;
        for py in miny..=maxy {
            let fy = py as f32 + 0.5;
            for px in minx..=maxx {
                let fx = px as f32 + 0.5;
                let l0 = ((b.y - c.y) * (fx - c.x) + (c.x - b.x) * (fy - c.y)) * inv_denom;
                if l0 < -1e-5 || l0 > 1.0 + 1e-5 {
                    continue;
                }
                let l1 = ((c.y - a.y) * (fx - c.x) + (a.x - c.x) * (fy - c.y)) * inv_denom;
                if l1 < -1e-5 || l0 + l1 > 1.0 + 1e-5 {
                    continue;
                }
                let l2 = 1.0 - l0 - l1;
                let invz = l0 / a.z + l1 / b.z + l2 / c.z;
                if invz <= 0.0 {
                    continue;
                }
                let z = 1.0 / invz;
                let idx = py as usize * w + px as usize;
                if z < zbuf[idx] {
                    zbuf[idx] = z;
                    fb[idx] = col;
                }
            }
        }
        if wireframe {
            draw_line(fb, w, h, a, b, 0x00b8d4ff);
            draw_line(fb, w, h, b, c, 0x00b8d4ff);
            draw_line(fb, w, h, c, a, 0x00b8d4ff);
        }
    }
}

fn draw_line(fb: &mut [u32], w: usize, h: usize, a: ScreenVert, b: ScreenVert, color: u32) {
    let mut x0 = a.x.round() as i64;
    let mut y0 = a.y.round() as i64;
    let x1 = b.x.round() as i64;
    let y1 = b.y.round() as i64;
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut guard = 0;
    loop {
        if x0 >= 0 && y0 >= 0 && (x0 as usize) < w && (y0 as usize) < h {
            fb[y0 as usize * w + x0 as usize] = color;
        }
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
        guard += 1;
        if guard > 100_000 {
            break;
        }
    }
}

#[inline]
fn pack(rgb: [f32; 3]) -> u32 {
    let r = (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u32;
    let g = (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u32;
    let b = (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u32;
    (r << 16) | (g << 8) | b
}

fn write_ppm(path: &str, fb: &[u32], w: usize, h: usize) -> std::io::Result<()> {
    let f = File::create(path)?;
    let mut out = BufWriter::new(f);
    write!(out, "P6\n{} {}\n255\n", w, h)?;
    let mut bytes = Vec::with_capacity(w * h * 3);
    for &p in fb {
        bytes.push(((p >> 16) & 0xff) as u8);
        bytes.push(((p >> 8) & 0xff) as u8);
        bytes.push((p & 0xff) as u8);
    }
    out.write_all(&bytes)?;
    Ok(())
}

fn pick_model() -> Option<String> {
    let output = Command::new("zenity")
        .args([
            "--file-selection",
            "--title=Abrir modelo 3D",
            "--file-filter=Modelos 3D | *.glb *.gltf",
            "--file-filter=Todos los ficheros | *",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let selected = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!selected.is_empty()).then_some(selected)
}

fn usage() {
    println!(
        "glb-viewer-native {} — lightweight Linux GLB/glTF viewer\n\
\nUSAGE:\n  glb-viewer [OPTIONS] [model.glb|model.gltf]\n\
\nOPTIONS:\n  --width <px>         Window/screenshot width   [default: 1024]\n  --height <px>        Window/screenshot height  [default: 768]\n  --wireframe          Start with wireframe overlay\n  --screenshot <out.ppm>  Render one frame to a PPM file and exit (no X11 needed)\n  --info               Print model statistics and exit (no X11 needed)\n  -h, --help           Show this help\n\
\nCONTROLS (window):\n  Left drag: orbit   Right/Middle drag: pan   Wheel: zoom\n  R: reset view   W: wireframe   +/-: zoom   Esc/Q: quit",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut path: Option<String> = None;
    let mut width = 1024usize;
    let mut height = 768usize;
    let mut screenshot: Option<String> = None;
    let mut info_only = false;
    let mut wireframe = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                usage();
                return;
            }
            "--info" => info_only = true,
            "--wireframe" => wireframe = true,
            "--width" => {
                i += 1;
                width = args.get(i).and_then(|s| s.parse().ok()).unwrap_or_else(|| {
                    eprintln!("invalid --width");
                    std::process::exit(2);
                });
            }
            "--height" => {
                i += 1;
                height = args.get(i).and_then(|s| s.parse().ok()).unwrap_or_else(|| {
                    eprintln!("invalid --height");
                    std::process::exit(2);
                });
            }
            "--screenshot" => {
                i += 1;
                screenshot = args.get(i).cloned();
                if screenshot.is_none() {
                    eprintln!("missing value for --screenshot");
                    std::process::exit(2);
                }
            }
            a if a.starts_with('-') => {
                eprintln!("unknown option: {a}\n");
                usage();
                std::process::exit(2);
            }
            a => {
                if path.replace(a.to_string()).is_some() {
                    eprintln!("only one model path is supported");
                    std::process::exit(2);
                }
            }
        }
        i += 1;
    }
    let Some(path) = path.or_else(|| {
        if info_only || screenshot.is_some() {
            eprintln!("a model path is required for --info and --screenshot");
            std::process::exit(2);
        }
        pick_model()
    }) else {
        eprintln!("no se seleccionó ningún modelo");
        return;
    };
    width = width.clamp(160, 4096);
    height = height.clamp(120, 4096);

    let t0 = Instant::now();
    let scene = match load_scene(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error loading {path}: {e}");
            std::process::exit(1);
        }
    };
    let load_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let (center, radius) = scene.center_radius();

    if info_only || screenshot.is_some() {
        let mut cam = Camera::from_scene(&scene);
        cam.dist = radius / (Camera::FIXED_FOVY * 0.5).tan() * 1.15;
        let meta = serde_json::json!({
            "file": path,
            "vertices": scene.vertices,
            "triangles": scene.tris.len(),
            "skipped_primitives": scene.skipped_prims,
            "bounds_min": scene.bmin,
            "bounds_max": scene.bmax,
            "center": center,
            "radius": radius,
            "load_ms": load_ms,
        });
        println!("{meta}");
        if let Some(out) = screenshot {
            let mut fb = vec![0u32; width * height];
            let mut zb = vec![0.0f32; width * height];
            let tr = Instant::now();
            render(&scene, &cam, width, height, wireframe, &mut fb, &mut zb);
            if let Err(e) = write_ppm(&out, &fb, width, height) {
                eprintln!("error writing {out}: {e}");
                std::process::exit(1);
            }
            eprintln!(
                "screenshot {}x{} -> {out} (render {:.1} ms)",
                width,
                height,
                tr.elapsed().as_secs_f64() * 1000.0
            );
        }
        return;
    }

    let mut opts = WindowOptions::default();
    opts.resize = true;
    let mut window = match Window::new("GLB Viewer Native", width, height, opts) {
        Ok(w) => w,
        Err(e) => {
            eprintln!(
                "could not open X11 window: {e}\nTry --screenshot out.ppm for headless rendering."
            );
            std::process::exit(1);
        }
    };
    let _ = window.set_target_fps(60);
    let _ =
        window.set_title(&format!(
        "GLB Viewer Native — {} | drag orbit · RMB pan · wheel zoom · R reset · W wire · Esc quit",
        Path::new(&path).file_name().and_then(|s| s.to_str()).unwrap_or("model")
    ));

    let mut cam = Camera::from_scene(&scene);
    let mut fb = vec![0u32; width * height];
    let mut zbuf = vec![0.0f32; width * height];
    let mut last_mouse: Option<(f32, f32)> = None;
    let mut had_left = false;
    let mut had_right = false;
    let mut had_middle = false;
    let mut last_size = (width, height);

    while window.is_open()
        && !window.is_key_down(Key::Escape)
        && !window.is_key_pressed(Key::Q, KeyRepeat::No)
    {
        let (cw, ch) = window.get_size();
        if cw != last_size.0 || ch != last_size.1 {
            width = cw.clamp(160, 4096);
            height = ch.clamp(120, 4096);
            fb.resize(width * height, 0);
            zbuf.resize(width * height, 0.0);
            last_size = (width, height);
        }
        if window.is_key_pressed(Key::R, KeyRepeat::No) {
            cam.reset(&scene);
        }
        if window.is_key_pressed(Key::W, KeyRepeat::No) {
            wireframe = !wireframe;
        }
        if window.is_key_down(Key::Equal) || window.is_key_down(Key::Up) {
            cam.dist *= 0.985;
        }
        if window.is_key_down(Key::Minus) || window.is_key_down(Key::Down) {
            cam.dist *= 1.015;
        }
        if let Some((_, wy)) = window.get_scroll_wheel() {
            cam.dist *= (1.0 - wy * 0.09).clamp(0.3, 3.0);
        }
        cam.dist = cam.dist.clamp(cam.radius * 0.05, cam.radius * 100.0);

        let mouse = window.get_mouse_pos(MouseMode::Clamp);
        let left = window.get_mouse_down(MouseButton::Left);
        let right = window.get_mouse_down(MouseButton::Right);
        let middle = window.get_mouse_down(MouseButton::Middle);
        if let (Some((mx, my)), Some((lx, ly))) = (mouse, last_mouse) {
            let dx = mx - lx;
            let dy = my - ly;
            if left && had_left {
                cam.yaw -= dx * 0.008;
                cam.pitch = (cam.pitch + dy * 0.008).clamp(-1.45, 1.45);
            }
            if (right && had_right) || (middle && had_middle) {
                let (_, _, r, u) = cam.basis();
                let scale = cam.dist * 0.0016;
                cam.target = add(cam.target, add(mul(r, -dx * scale), mul(u, dy * scale)));
            }
        }
        last_mouse = mouse;
        had_left = left;
        had_right = right;
        had_middle = middle;

        render(&scene, &cam, width, height, wireframe, &mut fb, &mut zbuf);
        if window.update_with_buffer(&fb, width, height).is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec_math_basics() {
        let n = normalize(cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
        assert!((n[2] - 1.0).abs() < 1e-6);
        let id = Mat4::identity();
        let a = id.point([2.0, -3.0, 4.0], 1.0);
        assert_eq!(a, [2.0, -3.0, 4.0]);
    }

    #[test]
    fn loads_sample_ring() {
        let s = load_scene("../../sample/ring.glb").expect("sample ring.glb should load");
        assert_eq!(s.tris.len(), 11232);
        assert!(s.vertices >= 6000);
        assert!(s.bmax[0] > 0.4 && s.bmin[0] < -0.4);
    }
}
