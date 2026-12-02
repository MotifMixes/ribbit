//! Boots the Didj from a NAND built from its firmware packages and prints
//! the UART output and the registers the software touched that have no
//! model yet (milestone 2):
//!   cargo run -p ribbit-didj --example didjboot -- <folder of .lfp files> [million instructions]

use ribbit_didj::machine::Didj;
use ribbit_didj::package::Meta;

/// The menu art of the game on the cartridge dump at `path`.
fn cart_art(path: &str) -> Vec<u8> {
    use ribbit_core::fatfs;
    let data = std::fs::read(path).expect("can't read the cartridge");
    let volume = if ribbit_didj::cart::is_volume(&data) { data } else { ribbit_didj::cart::volume(&data).expect("no cartridge volume") };
    fatfs::list(&volume, "")
        .unwrap()
        .into_iter()
        .filter(|e| e.is_dir)
        .find_map(|e| {
            let meta = Meta::parse(&String::from_utf8_lossy(&fatfs::read_file(&volume, &format!("{}/meta.inf", e.name))?));
            // LargeIcon when panel-sized (`menu_art` in the app).
            let read = |k: &str| fatfs::read_file(&volume, &format!("{}/{}", e.name, meta.get(k)?));
            let large = read("LargeIcon").filter(|p| p.len() > 24 && u32::from_be_bytes(p[16..20].try_into().unwrap()) >= 256);
            large.or_else(|| read("PreviewImage")).or_else(|| read("LargeIcon"))
        })
        .expect("no art on the cartridge")
}

/// The mean difference of two pictures' red, green and blue (0-255),
/// infinite when their sizes differ.
fn screen_diff(px: &[u32], art: &[u32]) -> f64 {
    if px.len() != art.len() {
        return f64::INFINITY;
    }
    let sum: u64 = px.iter().zip(art).map(|(a, b)| [16, 8, 0].iter().map(|s| ((a >> s) as u8).abs_diff((b >> s) as u8) as u64).sum::<u64>()).sum();
    sum as f64 / (px.len() * 3) as f64
}

/// A PNG as ARGB pixels.
fn read_art(png: &[u8]) -> ribbit_didj::autostart::Art {
    let mut dec = png::Decoder::new(std::io::Cursor::new(png));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = dec.read_info().expect("not a PNG");
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).expect("bad PNG");
    let n = info.color_type.samples();
    let pixels = buf[..info.buffer_size()]
        .chunks(n)
        .map(|c| match c {
            [r, g, b, a] => u32::from_be_bytes([*a, *r, *g, *b]),
            [r, g, b] => u32::from_be_bytes([0xFF, *r, *g, *b]),
            [l, a] => u32::from_be_bytes([*a, *l, *l, *l]),
            [l] => u32::from_be_bytes([0xFF, *l, *l, *l]),
            _ => 0,
        })
        .collect();
    ribbit_didj::autostart::Art { width: info.width as usize, pixels }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = args.first().expect("usage: didjboot <folder of .lfp files> [million instructions]");
    let millions: u64 = args.get(1).map_or(50, |s| s.parse().expect("not a number"));

    // DIDJ_NO_BRIO=1 leaves Brio erased (the console then formats it).
    let mut flash = ribbit_didj::nand_from_packages(dir.as_ref(), std::env::var_os("DIDJ_NO_BRIO").is_none()).unwrap_or_else(|e| panic!("{e}"));
    // DIDJ_CARRY=<file>: a save made on another image, its files carried
    // over as the app does (ribbit_didj::carry).
    if let Ok(path) = std::env::var("DIDJ_CARRY") {
        let files = ribbit_didj::carry::user_files(&std::fs::read(&path).expect("can't read the save"), &flash).unwrap_or_else(|e| panic!("{e}"));
        eprintln!("carried {} files", files.len());
        flash = ribbit_didj::nand_with_files(dir.as_ref(), true, &files).unwrap_or_else(|e| panic!("{e}")).0;
    }
    // DIDJ_SAVE=<file>: apply the app's saved NAND changes (.nandblocks).
    if let Ok(path) = std::env::var("DIDJ_SAVE") {
        flash.apply_changes(&std::fs::read(&path).expect("can't read the save")).unwrap_or_else(|e| panic!("{e}"));
    }
    // Enhanced mode's fixes (ribbit_didj::enhanced); DIDJ_ORIGINAL=1 runs
    // the firmware as shipped.
    let original = ribbit_didj::nand_from_packages(dir.as_ref(), std::env::var_os("DIDJ_NO_BRIO").is_none()).unwrap_or_else(|e| panic!("{e}"));
    // The image's fingerprint, as the app keeps it beside a save (.nandimage).
    eprintln!("image {:08x}", original.fingerprint());
    let enhanced = std::env::var_os("DIDJ_ORIGINAL").is_none();
    let fixed = ribbit_didj::enhanced::apply(&mut flash, &original, enhanced);
    eprintln!("enhanced: {fixed} fixes; factory data added: {}", flash.add_factory_data());
    // /Didj's free cluster count, as the app sets it at each power-on.
    eprintln!("free cluster count set: {:?}", ribbit_didj::brio::set_free_count(&mut flash));

    let base = flash.clone();
    let mut didj = Didj::with_sdram(flash, ribbit_didj::enhanced::sdram_size(enhanced));
    // DIDJ_GA3D_PIXEL=<n>: the 3D engine's cycles per pixel drawn (0: draws
    // in no time, as before 1.8.0).
    if let Some(n) = std::env::var("DIDJ_GA3D_PIXEL").ok().and_then(|v| v.parse().ok()) {
        didj.bus.ga3d.cycles_per_pixel = n;
    }
    // DIDJ_HD=<n>: the 3D engine also draws at n times the resolution;
    // DIDJ_FRAME and DIDJ_FRAMES save that picture. DIDJ_HD_TEX=0: without
    // upscaled textures.
    if let Some(n) = std::env::var("DIDJ_HD").ok().and_then(|v| v.parse().ok()) {
        didj.bus.ga3d.hd.set_scale(n);
    }
    didj.bus.ga3d.hd_textures = std::env::var("DIDJ_HD_TEX").map_or(true, |v| v != "0");
    // DIDJ_DITHER=1: the 3D engine dithers where games ask (the app's
    // "3D dithering (original)").
    didj.bus.ga3d.dither = std::env::var("DIDJ_DITHER").is_ok_and(|v| v == "1");
    // DIDJ_FONT_LOG=1: prints each glyph the font module draws (HD on).
    let font_log = std::env::var_os("DIDJ_FONT_LOG").is_some();
    didj.fonts.log = font_log;
    // DIDJ_CPU_SCALE=<n>: the processor at n times its clock.
    if let Some(n) = std::env::var("DIDJ_CPU_SCALE").ok().and_then(|v| v.parse().ok()) {
        didj.set_cpu_scale(n);
    }
    // DIDJ_CART=<file>: a cartridge dump in the slot (or an image of its
    // FAT volume).
    if let Ok(path) = std::env::var("DIDJ_CART") {
        let mut data = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        if ribbit_didj::cart::is_volume(&data) {
            data = ribbit_didj::cart::from_volume(&data).unwrap_or_else(|e| panic!("{e}"));
        }
        didj.bus.cart = Some(ribbit_didj::cart::Cart::new(data).unwrap_or_else(|e| panic!("{e}")));
    }
    // DIDJ_JIT=0 runs the interpreter alone; DIDJ_JIT=exact runs blocks only
    // where they fit in the slice (results identical to the interpreter's).
    let jit_mode = std::env::var("DIDJ_JIT").unwrap_or_default();
    didj.jit.enabled &= jit_mode != "0";
    didj.exact = jit_mode == "exact";
    // DIDJ_NAND_CHECK=1: compare the native NAND functions with the
    // kernel's own code (use DIDJ_JIT=0).
    // DIDJ_NO_NATIVE=1: the kernel's NAND functions run as its code.
    if std::env::var_os("DIDJ_NO_NATIVE").is_some() {
        didj.no_native_nand();
    }
    if std::env::var_os("DIDJ_NAND_CHECK").is_some() {
        didj.nand_check = Some(Default::default());
    }
    // DIDJ_JIT_PROFILE=1 counts the interpreted instructions by kind.
    didj.jit.profile = std::env::var_os("DIDJ_JIT_PROFILE").is_some();
    let mut ran = 0;
    let mut last_pc = u32::MAX;
    let mut same = 0;
    // Where the CPU is, sampled once per million instructions: 4 KB page -> count.
    let mut samples = std::collections::HashMap::<u32, u32>::new();
    // DIDJ_SAMPLE_BITS=<n>: sample by 2^n-byte block (12, pages).
    // DIDJ_SAMPLE_FROM/DIDJ_SAMPLE_TO=<millions>: only then.
    let sample_from: u64 = std::env::var("DIDJ_SAMPLE_FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let sample_to: u64 = std::env::var("DIDJ_SAMPLE_TO").ok().and_then(|v| v.parse().ok()).unwrap_or(u64::MAX);
    let sample_mask = !((1u32 << std::env::var("DIDJ_SAMPLE_BITS").ok().and_then(|v| v.parse().ok()).unwrap_or(12)) - 1);
    // DIDJ_TYPE=$'ps\nls /Didj': shell commands, one per line, typed one per "# " prompt on UART0.
    let typed = std::env::var("DIDJ_TYPE").unwrap_or_default();
    let mut commands = typed.lines().filter(|c| !c.is_empty()).map(|c| format!("{c}
"));
    let (mut prompts, mut len, mut quiet) = (0, 0, 0);
    // DIDJ_WAV=<file> saves the sound sent to PCM out (16-bit stereo).
    let frames_dir = std::env::var("DIDJ_FRAMES").ok();
    // DIDJ_FRAME_EVERY=<millions>: how often DIDJ_FRAMES looks (100);
    // DIDJ_FRAMES_FROM=<millions>: not before then.
    let frame_every: u64 = std::env::var("DIDJ_FRAME_EVERY").ok().and_then(|v| v.parse().ok()).unwrap_or(100) * 1_000_000;
    let frames_from: u64 = std::env::var("DIDJ_FRAMES_FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(0) * 1_000_000;
    // DIDJ_FRAME_CYCLES=<millions>: look every that many million cycles
    // instead (screen times stay right while the processor idles).
    let frame_cycles: Option<u64> = std::env::var("DIDJ_FRAME_CYCLES").ok().and_then(|v| v.parse().ok());
    let mut last_frame = Vec::new();
    // DIDJ_SPEED=1: after each second of Didj time, how long it took (100%
    // is as fast as a real Didj).
    let speed = std::env::var_os("DIDJ_SPEED").is_some();
    let skip_from: Option<u64> = std::env::var("DIDJ_SKIP").ok().and_then(|v| v.parse().ok());
    let (mut lap, mut lap_m, mut lap_flips, mut lap_instr) = (std::time::Instant::now(), 0, 0, 0);
    let mut wav: Vec<u8> = Vec::new();
    // DIDJ_KEYS="50000:RIGHT 60000:A+90": at that many million cycles (the
    // run's count), hold a button for 30 million (or the number after +).
    // DIDJ_KEYS_AFTER=<png>: the times (and holds, 80 by default) are ms of
    // Didj time from when the screen first looks like that picture (its
    // size, mean difference under 3), to press keys at the same moment as
    // didjhle's DIDJ_HLE_KEYS_AFTER. "a.png;b.png" with DIDJ_KEYS="<keys>;
    // <keys>": the second list from when b.png shows after a.png.
    // DIDJ_KEYS_FLIPS=<n>: from the n-th list on (0 = the first), times and
    // holds count frames shown (MLC flips), so both runs give a key to the
    // same game frame (still screens don't flip: menus stay in ms).
    let flips_from: Option<usize> = std::env::var("DIDJ_KEYS_FLIPS").ok().and_then(|v| v.parse().ok());
    let mut flip_keys: Vec<(u64, u64, u32)> = Vec::new();
    let afters: Vec<_> = std::env::var("DIDJ_KEYS_AFTER").map_or(Vec::new(), |v| v.split(';').map(|p| read_art(&std::fs::read(p).expect("can't read DIDJ_KEYS_AFTER"))).collect());
    let mut after = afters.iter().enumerate().peekable();
    let scripts: Vec<Vec<(u64, Option<u64>, u32)>> = std::env::var("DIDJ_KEYS")
        .unwrap_or_default()
        .split(';')
        .map(|list| list.split_whitespace()
        .map(|k| {
            let (at, name) = k.split_once(':').expect("DIDJ_KEYS entries are <millions>:<button>");
            let (name, hold) = name.split_once('+').map_or((name, None), |(n, h)| (n, Some(h.parse().expect("bad DIDJ_KEYS hold"))));
            use ribbit_didj::machine::button::*;
            let bit = match name {
                "LEFT" => LEFT,
                "RIGHT" => RIGHT,
                "UP" => UP,
                "DOWN" => DOWN,
                "A" => A,
                "B" => B,
                "L" => L,
                "R" => R,
                "MENU" => MENU,
                "HINT" => HINT,
                "PAUSE" => PAUSE,
                "POWER" => POWER,
                _ => panic!("unknown button {name}"),
            };
            (at.parse().expect("bad DIDJ_KEYS time"), hold, bit)
        })
        .collect())
        .collect();
    let mut keys: Vec<(u64, u64, u32)> = if afters.is_empty() { scripts[0].iter().map(|&(at, hold, bit)| (at, hold.unwrap_or(30), bit)).collect() } else { Vec::new() };
    // DIDJ_START=<png>: start the game with this art (its meta.inf
    // LargeIcon or PreviewImage) from the menu, as the app does; "cart":
    // the cartridge's game.
    let art = std::env::var("DIDJ_START").ok().map(|p| {
        let png = if p == "cart" { cart_art(&std::env::var("DIDJ_CART").expect("DIDJ_START=cart needs DIDJ_CART")) } else { std::fs::read(&p).expect("can't read the art") };
        read_art(&png)
    });
    let mut auto = art.clone().map(ribbit_didj::autostart::AutoStart::new);
    let per_frame = (didj.cpu_hz() / 60 / 1_000_000).max(1);
    let mut auto_buttons = 0;
    let mut last_buttons = 0;
    let mut pcm_queue = (0u64, 0u64, 0u64, u64::MAX);
    for m in 0..millions {
        if let Some(&(i, art)) = after.peek()
            && m % per_frame == 0
            && screen_diff(&didj.bus.frame().2, &art.pixels) < 3.0
        {
            println!("screen {i} matched at {m} million cycles");
            let millions = |ms: u64| ms * didj.cpu_hz() / 1_000_000_000;
            let script = scripts.get(i).into_iter().flatten();
            if flips_from.is_some_and(|n| i >= n) {
                let f = didj.bus.flips;
                flip_keys.extend(script.map(|&(at, hold, bit)| (f + at, hold.unwrap_or(2), bit)));
            } else {
                keys.extend(script.map(|&(at, hold, bit)| (m + millions(at), millions(hold.unwrap_or(80)), bit)));
            }
            after.next();
        }
        didj.bus.buttons = keys.iter().filter(|&&(at, hold, _)| (at..at + hold).contains(&m)).fold(0, |b, &(_, _, k)| b | k);
        didj.bus.buttons |= flip_keys.iter().filter(|&&(at, hold, _)| (at..at + hold).contains(&didj.bus.flips)).fold(0, |b, &(_, _, k)| b | k);
        if let Some(a) = &mut auto
            && m % per_frame == 0
        {
            let (w, _, px) = didj.bus.frame();
            let b = a.frame(if w == 320 { &px } else { &[] }, 0);
            if b != 0 && auto_buttons == 0 {
                println!("autostart: buttons {b:#x} at {m} million");
            }
            auto_buttons = b;
            // Dropped once its last press has ended (as the app does).
            if a.done() && b == 0 {
                auto = None;
            }
        }
        didj.bus.buttons |= auto_buttons;
        // A press, with how much sound has gone out by then (stereo frames
        // in DIDJ_WAV): the sound's lag is measured from there.
        if didj.bus.buttons & !last_buttons != 0 {
            println!("press {:#x} at {m} million cycles, wav frame {}", didj.bus.buttons & !last_buttons, wav.len() / 4);
        }
        last_buttons = didj.bus.buttons;
        // How far ahead the Didj's sound is queued (ms), from its start.
        if !wav.is_empty() {
            let q = didj.bus.dma.pcm_queued() * 1000 / (didj.bus.dma.pcm_rate * 4).max(1);
            pcm_queue = (pcm_queue.0 + q, pcm_queue.1 + 1, pcm_queue.2.max(q), pcm_queue.3.min(q));
        }
        // DIDJ_SKIP=<millions>: frame skipping on from then (2 of every 3
        // frames).
        didj.bus.skip_frames = skip_from.is_some_and(|f| m >= f);
        let out = didj.bus.uart.first().map_or("", |s| s.as_str());
        (quiet, len) = if out.len() == len { (quiet + 1, len) } else { (0, out.len()) };
        let seen = out.matches("# ").count();
        // A new prompt, then 50 million instructions without output.
        if seen > prompts && quiet >= 50 {
            prompts = seen;
            if let Some(c) = commands.next() {
                didj.bus.uart_rx.extend(c.bytes());
            }
        }
        // DIDJ_STATE_CHECK=<millions>: there, save a state, run 200 million,
        // load it and run them again; the CPU and SDRAM must match (use
        // DIDJ_JIT=exact or 0: the JIT starts empty after a load).
        if std::env::var("DIDJ_STATE_CHECK").ok().and_then(|v| v.parse::<u64>().ok()) == Some(m) {
            let t = std::time::Instant::now();
            let state = didj.save_state(&base);
            println!("state: {} bytes, saved in {:?}", state.len(), t.elapsed());
            let run = |d: &mut Didj| {
                for _ in 0..200 {
                    d.run(1_000_000);
                }
                (d.cpu.clone(), d.bus.sdram.clone())
            };
            let first = run(&mut didj);
            let t = std::time::Instant::now();
            didj.load_state(&state, &base).unwrap();
            println!("loaded in {:?}", t.elapsed());
            let second = run(&mut didj);
            let (mut a, mut b) = (first.0.clone(), second.0.clone());
            // Left out of states: the log, and the JIT's TLB flush count.
            (a.undefined_log, b.undefined_log) = (Vec::new(), Vec::new());
            (a.cp15.generation, b.cp15.generation) = (0, 0);
            let differ = first.1.iter().zip(&second.1).filter(|(a, b)| a != b).count();
            println!("state check: CPU {}, SDRAM bytes differing {differ}", if a == b { "same" } else { "DIFFERENT" });
        }
        let n = didj.run(1_000_000);
        if didj.bus.powered_off {
            println!("powered off after {m} million");
            // DIDJ_POWER_ON=1: turned on again, as the app does (after a
            // cartridge's update).
            if std::env::var_os("DIDJ_POWER_ON").is_none() {
                break;
            }
            let (flash, cart, sdram, milli) = (std::mem::take(&mut didj.bus.nand), didj.bus.cart.take(), didj.bus.sdram.len(), didj.cpu_milli());
            let (scale, textures) = (didj.bus.ga3d.hd.scale, didj.bus.ga3d.hd_textures);
            didj = Didj::with_sdram(flash, sdram);
            didj.bus.ga3d.hd.set_scale(scale);
            didj.bus.ga3d.hd_textures = textures;
            didj.fonts.log = font_log;
            didj.set_cpu_milli(milli);
            didj.bus.cart = cart;
            auto = art.clone().map(ribbit_didj::autostart::AutoStart::new);
        }
        if wav.is_empty() && !didj.bus.dma.pcm.is_empty() {
            println!("sound starts at {m} million cycles, {} million instructions", didj.cpu.instructions / 1_000_000);
        }
        wav.extend(didj.bus.dma.pcm.drain(..));
        ran += n;
        if speed && (m + 1 - lap_m) * 1_000_000 >= didj.cpu_hz() {
            let pct = ((m + 1 - lap_m) * 1_000_000) as f64 / didj.cpu_hz() as f64 / lap.elapsed().as_secs_f64() * 100.0;
            let busy = (didj.cpu.instructions - lap_instr) as f64 / ((m + 1 - lap_m) * 1_000_000) as f64 * 100.0;
            println!("speed at {} million: {pct:.0}%, {} frames shown, {busy:.0}% busy", m + 1, didj.bus.flips - lap_flips);
            (lap, lap_m, lap_flips, lap_instr) = (std::time::Instant::now(), m + 1, didj.bus.flips, didj.cpu.instructions);
        }
        // DIDJ_FRAMES=<folder> saves the screen every 100 million
        // instructions when it has changed.
        if let Some(dir) = &frames_dir
            && ran >= frames_from
            && frame_cycles.map_or(ran / frame_every != (ran - n) / frame_every, |c| (m + 1) % c.max(1) == 0)
        {
            let (w, h, px) = didj.bus.frame_hd();
            if px != last_frame {
                let mut f = format!("P6
{w} {h}
255
").into_bytes();
                f.extend(px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
                std::fs::write(format!("{dir}/frame_{:06}.ppm", ran / 1_000_000), f).expect("can't write a frame");
                println!("frame {} at {m} million cycles, mlc {}", ran / 1_000_000, [0xC000_4000u32, 0xC000_4024, 0xC000_4038, 0xC000_4058, 0xC000_406C, 0xC000_407C, 0xC000_408C].map(|a| format!("{:08X}", didj.bus.reg(a))).join(" "));
                last_frame = px;
            }
        }
        if (sample_from..sample_to).contains(&m) {
            *samples.entry(didj.cpu.r[15] & sample_mask).or_default() += 1;
        }
        // A tight loop that never leaves one address range: report and stop.
        let pc = didj.cpu.r[15] & !0xFF;
        same = if pc == last_pc { same + 1 } else { 0 };
        last_pc = pc;
        if same >= 2000 {
            println!("stuck near {:#010x}", didj.cpu.r[15]);
            break;
        }
    }
    let t = &mut didj.bus.timers;
    let c = t.read(0xC000_1808);
    t.write(0xC000_1808, c & !0x20 | 0x40);
    let r = [0xC000_0814, 0xC000_0810, 0xC000_0820, 0xC000_1808, 0xC000_1804, 0xC000_1800].map(|a| t.read(a));
    println!("IC mask {:08x}:{:08x} pend {:08x}; timer0 ctrl {:08x} match {:08x} count {:08x}", r[0], r[1], r[2], r[3], r[4], r[5]);
    println!("{ran} instructions, pc {:#010x}, cpsr {:#x}", didj.cpu.r[15], didj.cpu.cpsr);
    println!("JIT: {:?}", didj.jit.stats);
    if didj.jit.profile {
        let c = didj.jit.stats.classes;
        println!("interpreted by kind: {}", ribbit_armjit::CLASSES.iter().zip(c).map(|(n, v)| format!("{n} {v}")).collect::<Vec<_>>().join(", "));
    }
    println!("PCM out: {} bytes, {} not zero", wav.len(), wav.iter().filter(|&&b| b != 0).count());
    if pcm_queue.1 > 0 {
        println!("sound queued at PCM out: {} ms on average, {}..{} ms", pcm_queue.0 / pcm_queue.1, pcm_queue.3, pcm_queue.2);
    }
    if let Ok(path) = std::env::var("DIDJ_WAV") {
        let rate = didj.bus.dma.pcm_rate as u32;
        let mut f = b"RIFF".to_vec();
        f.extend((36 + wav.len() as u32).to_le_bytes());
        f.extend(b"WAVEfmt ");
        f.extend(16u32.to_le_bytes());
        f.extend([1u16, 2].iter().flat_map(|v| v.to_le_bytes()));
        f.extend([rate, rate * 4].iter().flat_map(|v| v.to_le_bytes()));
        f.extend([4u16, 16].iter().flat_map(|v| v.to_le_bytes()));
        f.extend(b"data");
        f.extend((wav.len() as u32).to_le_bytes());
        f.extend(&wav);
        std::fs::write(&path, f).expect("can't write the WAV");
    }
    for (i, s) in didj.bus.uart.iter().enumerate() {
        if !s.is_empty() {
            println!("--- UART{i} ---\n{s}");
        }
    }
    println!("--- MLC (0xC0004000) ---");
    for row in (0..0xC0).step_by(0x10) {
        let v: Vec<String> = (0..4).map(|k| format!("{:08x}", didj.bus.reg(0xC000_4000 + row + 4 * k))).collect();
        println!("{row:02x}: {}", v.join(" "));
    }
    println!("--- unmodelled registers (address: first pc, reads, writes) ---");
    for (a, (pc, r, w)) in &didj.bus.touched {
        println!("{a:#010x}: {pc:#010x} r{r} w{w}");
    }
    println!("--- last unmodelled accesses (address pc r/w) ---");
    for (a, pc, w) in &didj.bus.recent {
        println!("{a:#010x} {pc:#010x} {}", if *w { "w" } else { "r" });
    }
    let mut hot: Vec<_> = samples.into_iter().collect();
    hot.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    let hot: Vec<String> = hot.iter().take(12).map(|(p, n)| format!("{p:08x}:{n}")).collect();
    println!("--- busiest pages (page:samples) ---
{}", hot.join(" "));
    let g = &didj.bus.ga3d;
    if font_log {
        println!("fonts: {} glyphs, {} textures drawn from outlines", didj.fonts.glyphs, didj.bus.ga3d.text.matched);
    }
    println!("--- GA3D: {} register writes, {} invalid commands, {} triangles, starts (control: count) ---", g.trace.len(), g.invalid, g.triangles);
    println!("{}", g.starts.iter().map(|(c, n)| format!("{c:#x}:{n}")).collect::<Vec<_>>().join(" "));
    println!("pixels (in, z fail, transparent, alpha fail, written): {:?}", g.pixels);
    // DIDJ_GA3D=<file> saves the GA3D register writes (offset value).
    if let Ok(path) = std::env::var("DIDJ_GA3D") {
        let t: String = g.trace.iter().map(|(o, v)| format!("{o:04x} {v:08x}
")).collect();
        std::fs::write(&path, t).expect("can't write the GA3D trace");
    }
    // DIDJ_FRAME=<file.ppm> saves the screen.
    if let Ok(path) = std::env::var("DIDJ_FRAME") {
        let (w, h, px) = didj.bus.frame_hd();
        let mut f = format!("P6
{w} {h}
255
").into_bytes();
        f.extend(px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
        std::fs::write(&path, f).expect("can't write the frame");
    }
    // DIDJ_DPC=1 prints the display controller's registers (non-zero).
    if std::env::var_os("DIDJ_DPC").is_some() {
        for a in (0xC000_3000..0xC000_3200).step_by(2) {
            let v = didj.bus.reg(a);
            if v != 0 {
                println!("DPC {a:08X} = {v:08X}");
            }
        }
        println!("cpu_hz {}", didj.cpu_hz());
    }
    if let Some(c) = &didj.nand_check {
        println!("NAND check: {} calls, {} differed, {} of another length", c.calls, c.differed, c.other_length);
    }
    // DIDJ_DUMP=<file> saves SDRAM, to disassemble the kernel.
    if let Ok(path) = std::env::var("DIDJ_DUMP") {
        std::fs::write(&path, &didj.bus.sdram).expect("can't write the dump");
    }
    // DIDJ_SAVE_OUT=<file> writes the NAND's changes from the one built
    // from the packages, as the app saves them (.nandblocks).
    if let Ok(path) = std::env::var("DIDJ_SAVE_OUT") {
        let base = ribbit_didj::nand_from_packages(dir.as_ref(), true).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&path, didj.bus.nand.changes_from(&base)).expect("can't write the save");
    }
    // DIDJ_NAND=<file> saves the Brio partition, each page with its spare area.
    if let Ok(path) = std::env::var("DIDJ_NAND") {
        let p = ribbit_didj::nand::partition("Brio").unwrap();
        let first = p.offset / ribbit_didj::nand::PAGE;
        let pages = (first..first + p.size / ribbit_didj::nand::PAGE).flat_map(|n| didj.bus.nand.page(n).to_vec());
        std::fs::write(&path, pages.collect::<Vec<u8>>()).expect("can't write the NAND");
    }
    for (pc, word) in didj.cpu.undefined_log.iter().take(10) {
        println!("undefined {word:#010x} at {pc:#010x}");
    }
}
