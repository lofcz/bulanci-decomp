use crate::font::BitmapFontProvider;
use crate::gfx::{Canvas, Color};
use crate::network::{NetworkClient, Route};
use bulanci_core::lockstep::Predictor;
use std::collections::VecDeque;
use std::fmt::Write;

const SAMPLE_MS: u64 = 250;
const SAMPLES: u64 = 24;
const STRIDE: i32 = 3;
const CHART_WIDTH: i32 = SAMPLES as i32 * STRIDE;
const LEFT: i32 = 10;
const TOP: i32 = 9;
const PING: Color = Color::new(115, 224, 245, 255);
const JITTER: Color = Color::new(255, 201, 95, 255);
const MISSED: Color = Color::new(255, 139, 115, 255);

struct Column {
    time: u64,
    ping: u32,
    jitter: u32,
}

#[derive(Default)]
pub(super) struct NetGraph {
    labels: [[String; 3]; 3],
    widths: [i32; 3],
    late: bool,
    history: VecDeque<Column>,
}

impl NetGraph {
    fn record(&mut self, now_ms: u64, ping: u32, jitter: u32) {
        let time = now_ms / SAMPLE_MS;
        if let Some(last) = self.history.back_mut().filter(|last| last.time == time) {
            last.ping = last.ping.max(ping);
            last.jitter = last.jitter.max(jitter);
            return;
        }
        self.history
            .retain(|point| point.time <= time && time - point.time < SAMPLES);
        self.history.push_back(Column { time, ping, jitter });
    }

    pub(super) fn update(
        &mut self,
        now_ms: u64,
        client: &NetworkClient,
        peer: &Predictor,
        fonts: &BitmapFontProvider,
    ) {
        let Some(stats) = client.stats() else {
            return;
        };
        self.record(now_ms, stats.rtt_ms, stats.jitter_ms);
        let missed = client.missed_input_deadlines();
        self.late = missed > 0;
        for text in self.labels.iter_mut().flatten() {
            text.clear();
        }
        let [route, timing, ticks] = &mut self.labels;
        route[0].push_str(match stats.route {
            Route::Direct => "Přímo",
            Route::Probing => "Hledám trasu",
            Route::Relay => "Přes server",
        });
        write!(route[1], "Ping {} ms", stats.rtt_ms).unwrap();
        write!(route[2], "Kolísání {} ms", stats.jitter_ms).unwrap();
        write!(timing[0], "Vstup {} t", stats.input_delay).unwrap();
        write!(
            timing[1],
            "Interp. {} t",
            client.interpolation_delay_ticks()
        )
        .unwrap();
        write!(timing[2], "Pozdě {missed}").unwrap();
        write!(ticks[0], "Potvrzeno {}", peer.confirmed_tick()).unwrap();
        write!(ticks[1], "Predikce {}", peer.tick()).unwrap();
        write!(ticks[2], "Opravy {}", peer.rollbacks()).unwrap();
        let face = fonts.pick(14);
        for row in &self.labels {
            for (width, label) in self.widths.iter_mut().zip(row) {
                *width = (*width).max(face.measure(label, 0) as i32);
            }
        }
    }

    pub(super) fn draw(&self, canvas: &mut Canvas, fonts: &BitmapFontProvider) {
        let Some(latest) = self.history.back() else {
            return;
        };
        let face = fonts.pick(14);
        let row_height = face.line_height as i32 + 1;
        let height = 3 * row_height;
        let mut x = LEFT + 7;
        let mut columns = [0; 3];
        for (start, width) in columns.iter_mut().zip(self.widths) {
            *start = x;
            x += width + 10;
        }
        let width = x + CHART_WIDTH + 6 - LEFT;
        canvas.draw_rectangle(LEFT, TOP, width, height + 7, Color::new(0, 0, 0, 182));
        for (row, labels) in self.labels.iter().enumerate() {
            let y = TOP + 3 + row as i32 * row_height;
            for (col, label) in labels.iter().enumerate() {
                let ink = match (row, col) {
                    (0, 1) => PING,
                    (0, 2) => JITTER,
                    (1, 2) if self.late => MISSED,
                    _ => Color::WHITE,
                };
                face.draw_cell_top(canvas, label, columns[col] as f32, y as f32, ink, 0);
            }
        }
        let top = TOP + 5;
        let bottom = TOP + height + 1;
        let scale = self
            .history
            .iter()
            .map(|point| point.ping.max(point.jitter))
            .max()
            .unwrap()
            .max(1);
        let plot_height =
            |ms: u32| (ms as u64 * (bottom - top) as u64).div_ceil(scale as u64) as i32;
        canvas.draw_rectangle(
            x,
            top,
            CHART_WIDTH,
            bottom - top + 1,
            Color::new(255, 255, 255, 22),
        );
        for point in &self.history {
            let left = x + CHART_WIDTH - STRIDE * (1 + (latest.time - point.time) as i32);
            let ping = plot_height(point.ping);
            canvas.draw_rectangle(left, bottom - ping, 2, ping + 1, PING);
            if point.jitter > 0 {
                canvas.draw_rectangle(left, bottom - plot_height(point.jitter), 2, 1, JITTER);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_keeps_peaks_and_leaves_polling_gaps_empty() {
        let mut graph = NetGraph::default();
        graph.record(0, 21, 5);
        graph.record(SAMPLE_MS - 1, 36, 3);
        assert_eq!(graph.history.len(), 1);
        assert_eq!((graph.history[0].ping, graph.history[0].jitter), (36, 5));
        graph.record(4 * SAMPLE_MS, 60, 8);
        assert_eq!(graph.history.len(), 2);
        assert_eq!((graph.history[0].time, graph.history[1].time), (0, 4));
        for time in 5..=SAMPLES + 4 {
            graph.record(time * SAMPLE_MS, 20, 1);
        }
        assert_eq!(graph.history.len(), SAMPLES as usize);
        assert_eq!(graph.history[0].time, 5);
        graph.record(3 * SAMPLES * SAMPLE_MS, 6, 0);
        assert_eq!(graph.history.len(), 1);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires wgpu and the supplied game resources"]
    fn f3_draws_live_network_and_prediction_counters_only_while_enabled() -> anyhow::Result<()> {
        use crate::app::ClientApp;
        use crate::gpu::{ColorDepth, Renderer};
        use crate::input::Input;
        use crate::options::Options;
        use std::time::{Duration, Instant};
        use winit::keyboard::KeyCode;

        let options = Options::reference(
            ["--host", "127.0.0.1:0", "--level", "1", "--mute"].map(String::from),
        )?;
        let mut app = ClientApp::isolated(&options)?;
        assert!(app.audio.is_none());
        let address = app.game.client.as_ref().unwrap().local_addr()?;
        let mut guest = NetworkClient::join(address, "Kája")?;
        let mut input = Input::default();
        let start = Instant::now();
        while !app
            .game
            .session
            .as_ref()
            .is_some_and(|session| session.confirmed().0 >= 3 && session.countdown().is_none())
        {
            anyhow::ensure!(
                start.elapsed() < Duration::from_secs(8),
                "loopback match did not start"
            );
            guest.poll()?;
            app.update(&input, start.elapsed())?;
            std::thread::sleep(Duration::from_millis(2));
        }
        let mut renderer =
            futures_lite::future::block_on(Renderer::with_color_depth(None, ColorDepth::Rgb565))?;
        let mut capture = |app: &ClientApp| -> anyhow::Result<_> {
            let mut canvas = Canvas::new();
            app.draw_gameplay(&mut canvas);
            renderer.draw(&canvas)?;
            renderer.capture()
        };
        assert!(app.game.net_graph.is_none());
        let hidden = capture(&app)?;
        input.key(KeyCode::F3, true);
        app.update_game(&input, Duration::ZERO, false)?;
        let graph = app.game.net_graph.as_ref().unwrap();
        let client = app.game.client.as_ref().unwrap();
        let peer = app.game.session.as_ref().unwrap().network_peer().unwrap();
        let stats = client.stats().unwrap();
        assert_eq!(graph.labels[0][0], "Přímo");
        assert_eq!(graph.labels[0][1], format!("Ping {} ms", stats.rtt_ms));
        assert_eq!(
            graph.labels[0][2],
            format!("Kolísání {} ms", stats.jitter_ms)
        );
        assert_eq!(graph.labels[1][0], format!("Vstup {} t", stats.input_delay));
        assert_eq!(
            graph.labels[1][1],
            format!("Interp. {} t", client.interpolation_delay_ticks())
        );
        assert_eq!(
            graph.labels[1][2],
            format!("Pozdě {}", client.missed_input_deadlines())
        );
        assert_eq!(
            graph.labels[2][0],
            format!("Potvrzeno {}", peer.confirmed_tick())
        );
        assert_eq!(graph.labels[2][1], format!("Predikce {}", peer.tick()));
        assert_eq!(graph.labels[2][2], format!("Opravy {}", peer.rollbacks()));
        let visible = capture(&app)?;
        assert_eq!(graph.history.len(), 1);
        let row_height = app.fonts.pick(14).line_height as i32 + 1;
        let mut bright = [0; 3];
        for (x, y, pixel) in visible.enumerate_pixels() {
            if hidden[(x, y)] == *pixel {
                continue;
            }
            let (x, y) = (x as i32, y as i32);
            assert!((LEFT..LEFT + 400).contains(&x) && (TOP..TOP + 75).contains(&y));
            let row = (y - TOP - 3) / row_height;
            if (0..3).contains(&row) && pixel[1] > 180 {
                bright[row as usize] += 1;
            }
        }
        assert!(bright.into_iter().all(|count| count > 40));
        if let Some(dir) = std::env::var_os("BULANCI_MENU_CAPTURE_DIR") {
            std::fs::create_dir_all(&dir)?;
            visible.save(std::path::Path::new(&dir).join("client-net-graph.png"))?;
        }
        input.reset();
        input.key(KeyCode::F3, false);
        app.update_game(&input, Duration::ZERO, false)?;
        input.reset();
        input.key(KeyCode::F3, true);
        app.update_game(&input, Duration::ZERO, false)?;
        assert!(app.game.net_graph.is_none());
        assert!(capture(&app)? == hidden);
        Ok(())
    }
}
