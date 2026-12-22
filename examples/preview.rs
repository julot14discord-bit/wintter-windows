//! Planches de contrôle : `cargo run --release --example preview`.
use winter::art::*;
use winter::canvas::*;

fn save(cv: &Canvas, name: &str) {
    std::fs::create_dir_all("preview").unwrap();
    cv.pm.save_png(format!("preview/{name}.png")).unwrap();
}

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    let cd = Countdown::for_date(2026, 12, 22);
    if arg.is_empty() || arg == "decor" {
        let cols = 7;
        let mut cv = Canvas::new(cols * 250, 4 * 280);
        cv.rect(0.0, 0.0, 2000.0, 2000.0, rgb(0x6a8caf));
        for (i, k) in KINDS.iter().enumerate() {
            let s = render_decor(*k, 0, 1.0, 0.1, None, &cd);
            let (cx, cy) = ((i as i32 % cols as i32) * 250, (i as i32 / cols as i32) * 280);
            cv.paste(&s, cx + 125 - s.w / 2, cy + 272 - s.h, 1.0);
        }
        save(&cv, "decor");
    }
    if arg.is_empty() || arg == "scene" {
        let mut cv = Canvas::new(1400, 900);
        cv.rect(0.0, 0.0, 2000.0, 2000.0, rgb(0x33506f));
        cv.paste(&sleigh(1.5, 0), 10, 10, 1.0);
        cv.paste(&sleigh(1.5, 4), 680, 10, 1.0);
        cv.paste(&train(1.5, 0), 10, 220, 1.0);
        cv.paste(&train(1.5, 3), 680, 220, 1.0);
        for i in 0..5 {
            cv.paste(&bulb(3.0, BULBS[i]), 20 + i as i32 * 60, 390, 1.0);
            cv.paste(&crystal(60.0, i), 340 + i as i32 * 80, 390, 1.0);
            cv.paste(&crystal(18.0, i), 760 + i as i32 * 30, 400, 1.0);
        }
        for i in 0..4 {
            cv.paste(&splat(120.0, i), 920 + i as i32 * 120, 370, 1.0);
        }
        cv.paste(&snowball(60.0), 860, 470, 1.0);
        cv.paste(&frost(380, 1), 0, 510, 1.0);
        cv.paste(&cursor_arrow(32), 420, 520, 1.0);
        cv.paste(&cursor_arrow(128), 480, 520, 1.0);
        cv.paste(&cursor_hand(32), 640, 520, 1.0);
        cv.paste(&cursor_hand(128), 690, 520, 1.0);
        for (i, s) in [16u32, 32, 48, 128].iter().enumerate() {
            cv.paste(&icon(*s).sprite(), 420 + i as i32 * 60, 700, 1.0);
        }
        for (i, k) in [Kind::Cadeau, Kind::BouleNeige, Kind::Bonhomme].iter().enumerate() {
            cv.paste(&render_decor(*k, 1, 1.3, 0.3, Some(0.5), &cd), 860 + i as i32 * 180, 560, 1.0);
        }
        save(&cv, "scene");
    }
    if arg.is_empty() || arg == "wall" {
        let t = std::time::Instant::now();
        save(&wallpaper(1920, 1080), "wall");
        println!("wallpaper {:?}", t.elapsed());
    }
    if arg.is_empty() || arg == "ui" {
        use winter::panel::*;
        let cfg = winter::config::Config { trail: false, ..Default::default() };
        let mut p = Panel::new();
        p.hover = Some(Item::Add(Kind::Renne));
        p.render(1.0, &cfg, &cd);
        let t = std::time::Instant::now();
        let s = p.render(1.0, &cfg, &cd);
        println!("panneau {:?}", t.elapsed());
        let mut cv = Canvas::new(s.w as u32 + 40, s.h as u32 + 40);
        cv.rect(0.0, 0.0, 3000.0, 2000.0, rgb(0x7f9fc0));
        cv.paste(&s, 20, 20, 1.0);
        save(&cv, "panel");
        let bg = advent::background(1.0);
        let v = advent::View { year: 2026, opened: &[1, 2, 3, 6, 7, 12, 20], hover: Some(advent::Hit::Day(22)), message: winter::words::ADVENT[5].0, available: &|d| d <= 22, shake: None };
        let s = advent::render(1.0, &bg, &v);
        let mut cv = Canvas::new(s.w as u32 + 40, s.h as u32 + 200);
        cv.rect(0.0, 0.0, 3000.0, 2000.0, rgb(0x7f9fc0));
        cv.paste(&s, 20, 20, 1.0);
        cv.paste(&bubble(1.0, winter::words::GIFTS[1]), 40, 690, 1.0);
        cv.paste(&bubble(1.0, winter::words::GIFTS[6]), 340, 690, 1.0);
        cv.paste(&battle_banner(1.0), 40, 800, 1.0);
        save(&cv, "advent");
    }
    if arg.is_empty() || arg == "world" {
        world();
    }
}

fn world() {
    use winter::gfx::*;
    use winter::world::*;
    let p = Params { snow: true, amount: 0.45, wind: 0.35, pile: true, pile_height: 0.55, icicles: true, garland: true, window_lights: true, santa: true, train: true, trail: true };
    let mut w = World::new(p, 3);
    let (sw, sh) = (1920, 1080);
    w.set_monitors(&[Monitor { rect: Rect::new(0, 0, sw, sh), scale: 1.0, hidden: false }]);
    let wins = [
        Win { id: 9, rect: Rect::new(0, 1032, sw, sh), snow: true, taskbar: true, active: false },
        Win { id: 1, rect: Rect::new(980, 420, 1640, 860), snow: true, taskbar: false, active: true },
        Win { id: 2, rect: Rect::new(260, 240, 1120, 760), snow: true, taskbar: false, active: false },
        Win { id: 3, rect: Rect::new(1350, 170, 1840, 560), snow: true, taskbar: false, active: false },
    ];
    let mut bg = wallpaper(sw as u32, sh as u32);
    for (i, c) in [(3, 0xe9eef3u32), (2, 0xffffff), (1, 0x20242c), (0, 0x1a2230)] {
        let r = wins[i].rect;
        let (x, y, ww, h) = (r.l as f32, r.t as f32, r.w() as f32, r.h() as f32);
        bg.rrect(x, y, ww, h, if i == 0 { 0.0 } else { 8.0 }, rgb(c));
        if i > 0 {
            bg.rrect(x, y, ww, 32.0, 8.0, rgb([0, 0x2d333f, 0xdfe7ee, 0xc9d4de][i]));
        }
    }
    let mut buf = vec![0u32; (sw * sh) as usize];
    let mut dirty = Vec::new();
    let mut snap = |w: &mut World, name: &str| {
        let mut s = Surface { px: &mut buf, w: sw, h: sh, dirty: &mut dirty };
        w.draw(0, &mut s);
        let sp = Sprite { w: sw, h: sh, px: buf.clone() };
        let mut c = Canvas::new(sw as u32, sh as u32);
        c.paste(&bg.sprite(), 0, 0, 1.0);
        c.paste(&sp, 0, 0, 1.0);
        save(&c, name);
    };
    let dt = 1.0 / 60.0;
    for (i, secs) in [21, 80, 170].into_iter().enumerate() {
        for _ in 0..secs * 60 {
            w.set_windows(&wins, dt);
            w.update(dt, (-500, -500));
        }
        println!("t+{secs}s flocons {} neige {:?} {:?}", w.count_flakes(), w.snow_on(2), w.snow_on(9));
        snap(&mut w, &format!("world{i}"));
    }
    // Mesure du coût d'une image
    let mut b2 = vec![0u32; (sw * sh) as usize];
    let mut d2 = Vec::new();
    for (name, f) in [
        ("tout", (|_p| {}) as fn(&mut Params)),
        ("sans guirlande", |p| p.garland = false),
        ("sans lumières de fenêtre", |p| p.window_lights = false),
        ("flocons+neige", |p| { p.garland = false; p.window_lights = false; p.icicles = false }),
    ] {
    let full = w.p.clone();
    f(&mut w.p);
    let (mut u, mut d) = (0.0, 0.0);
    for _ in 0..300 {
        let t = std::time::Instant::now();
        w.set_windows(&wins, dt);
        w.update(dt, (-500, -500));
        u += t.elapsed().as_secs_f64();
        let t = std::time::Instant::now();
        w.draw(0, &mut Surface { px: &mut b2, w: sw, h: sh, dirty: &mut d2 });
        d += t.elapsed().as_secs_f64();
    }
    println!("{name:26} simulation {:.2} ms, dessin {:.2} ms", u / 0.3, d / 0.3);
    w.p = full;
    }
    // Fermeture d'une fenêtre, feu d'artifice, boules de neige
    w.fireworks(3.0);
    w.confetti(1500.0, 900.0);
    for x in 0..5 {
        w.throw(300.0 + x as f32 * 150.0, 420.0 + (x % 2) as f32 * 60.0);
    }
    for i in 0..100 {
        w.set_windows(&[wins[0], wins[1], wins[2]], dt);
        w.update(dt, (300 + i * 5, 232));
        if i == 28 {
            snap(&mut w, "world_fall");
        }
    }
    snap(&mut w, "world_fx");
}
