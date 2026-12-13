//! Captures two seconds of system audio and prints the analysis
//! (nothing is saved).
fn main() {
    glasswork_win::com_init_mta();
    let mut c = glasswork_win::capture::Capture::open(glasswork_win::capture::Source::System)
        .expect("open");
    println!("rate {}", c.rate);
    let mut buf = Vec::new();
    let t = std::time::Instant::now();
    let mut frames = 0;
    let mut a = glasswork_core::spectrum::Analyzer::new(c.rate);
    while t.elapsed().as_secs_f32() < 2.0 {
        c.read(&mut buf).expect("read");
        if buf.len() > 2048 {
            let start = buf.len() - 2048;
            buf.drain(..start);
        }
        let f = a.frame(&buf, 0.6, 1.0);
        frames += 1;
        if frames % 30 == 0 {
            let bars: String =
                f.b.iter()
                    .step_by(4)
                    .map(|v| [' ', '.', ':', '|', '#'][(*v as usize * 5 / 256).min(4)])
                    .collect();
            println!("[{bars}] level {} beat {}", f.l, f.beat);
        }
        std::thread::sleep(std::time::Duration::from_millis(33));
    }
}
