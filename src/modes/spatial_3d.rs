// src/modes/spatial_3d.rs
use crate::utils::{SimpleRng, wait_for_enter};
use std::io::{self, Write};
use crate::ui::Color as UIColor;
use crate::render_3d::CubeRenderer;
use crossterm::{
    event::{self, Event, KeyCode},
    execute, terminal, cursor,
};
use std::time::Duration;

#[derive(Clone, PartialEq, Debug)]
struct SpatialStimulus {
    x: usize,
    y: usize,
    z: usize,
    letter: char,
    color: UIColor,
}

pub struct Spatial3DGame {
    n_level: usize,
    target_n: usize,
    rng: SimpleRng,
}

impl Spatial3DGame {
    pub fn new(start_n: usize) -> Self {
        Spatial3DGame { n_level: start_n, target_n: 10, rng: SimpleRng::new() }
    }

    pub fn run(&mut self) {
        println!(">>> 进入模式: Phase 4 3D Spatial N-Back (Interactive) <<<");
        println!("目标: 从 N={} 练到 N={}", self.n_level, self.target_n);
        println!("控制:");
        println!("  [↑/↓/←/→] 旋转视角");
        println!("  [p] 匹配位置 (Position)");
        println!("  [l] 匹配字母 (Letter)");
        println!("  [c] 匹配颜色 (Color)");
        println!("  [Esc] 退出");
        wait_for_enter();

        // Enter Raw Mode
        terminal::enable_raw_mode().unwrap();
        execute!(io::stdout(), terminal::EnterAlternateScreen, cursor::Hide).unwrap();

        let result = self.game_loop();

        // Exit Raw Mode
        execute!(io::stdout(), cursor::Show, terminal::LeaveAlternateScreen).unwrap();
        terminal::disable_raw_mode().unwrap();

        // Show result message after cleaning up terminal
        match result {
             Ok(true) => println!(">>> 晋级! Phase 4 完成. <<<"),
             Ok(false) => println!(">>> 退出 Phase 4. <<<"),
             Err(e) => println!("Error: {}", e),
        }
    }

    fn game_loop(&mut self) -> io::Result<bool> {
        let mut renderer = CubeRenderer::new();

        loop {
            if self.n_level > self.target_n {
                return Ok(true);
            }

            let passed = self.play_round(&mut renderer)?;

            if passed {
                self.n_level += 1;
                // Show message in raw mode? hard.
                // We'll just continue or maybe show a flash.
            } else {
                // Repeat level
            }

            // Ask to continue? In raw mode, maybe just Key 'y' or 'n'
            // For now, let's just loop until Esc is pressed in play_round
            if !passed {
                 // If failed, maybe we want to stop?
                 // Let's just keep going for training.
            }
        }
    }

    fn play_round(&mut self, renderer: &mut CubeRenderer) -> io::Result<bool> {
        let rounds = 20 + (self.n_level * 2);
        let mut history: Vec<SpatialStimulus> = Vec::with_capacity(rounds);
        let mut score = 0;
        let max_score = rounds * 3;

        // Game Loop for the Round
        for i in 1..=rounds {
            let current = self.generate_stimulus();

            // Input state for this stimulus
            let mut input_p = false;
            let mut input_l = false;
            let mut input_c = false;
            let mut next_stimulus = false;

            // Timer for the stimulus (e.g. 3 seconds)
            // We need a loop to handle rotation while waiting
            let start_time = std::time::Instant::now();
            let duration = Duration::from_secs(3);

            while start_time.elapsed() < duration {
                // 1. Render Scene
                execute!(io::stdout(), terminal::Clear(terminal::ClearType::All))?;

                // Draw Header Info
                execute!(io::stdout(), cursor::MoveTo(0, 0))?;
                print!("Phase 4: 3D Spatial | Level: {}-Back | Round: {}/{}", self.n_level, i, rounds);
                execute!(io::stdout(), cursor::MoveTo(0, 1))?;
                print!("Controls: Arrows=Rotate, p/l/c=Match. Time: {:.1}s", (duration - start_time.elapsed()).as_secs_f32());

                // Draw Inputs
                execute!(io::stdout(), cursor::MoveTo(0, 2))?;
                print!("Inputs: [P:{}] [L:{}] [C:{}]",
                    if input_p { "YES" } else { " " },
                    if input_l { "YES" } else { " " },
                    if input_c { "YES" } else { " " }
                );

                renderer.draw(Some((current.x, current.y, current.z)), current.letter, current.color)?;

                // 2. Handle Input
                if event::poll(Duration::from_millis(50))? {
                    if let Event::Key(key) = event::read()? {
                        match key.code {
                            KeyCode::Esc => return Ok(false), // Quit
                            KeyCode::Left => renderer.angle_y -= 0.1,
                            KeyCode::Right => renderer.angle_y += 0.1,
                            KeyCode::Up => renderer.angle_x -= 0.1,
                            KeyCode::Down => renderer.angle_x += 0.1,
                            KeyCode::Char('p') => input_p = !input_p,
                            KeyCode::Char('l') => input_l = !input_l,
                            KeyCode::Char('c') => input_c = !input_c,
                            KeyCode::Enter => next_stimulus = true, // Skip
                            _ => {}
                        }
                    }
                }

                if next_stimulus { break; }
            }

            // Check Matches
            let (match_p, match_l, match_c) = self.check_match(&history, &current);

            // Logic: if match exists, input must be true. If no match, input must be false.
            // Actually N-Back usually requires input ONLY if match.
            // So: if match && input => Correct. if !match && !input => Correct.
            // if match && !input => Miss. if !match && input => False Positive.

            // Simplified scoring: +1 for correct decision per factor?
            // Or +1 only if match found and pressed?
            // Standard N-Back:
            // - Hit: Match & Press (+1)
            // - Miss: Match & No Press (-1 or 0)
            // - False Alarm: No Match & Press (-1 or 0)
            // - Correct Rejection: No Match & No Press (usually ignored or +1)

            // Let's stick to simple: +1 if correct decision.
            if match_p == input_p { score += 1; }
            if match_l == input_l { score += 1; }
            if match_c == input_c { score += 1; }

            history.push(current);
        }

        // Summary Screen (briefly or wait for enter)
        // We are in raw mode, so we can draw a summary box
        execute!(io::stdout(), terminal::Clear(terminal::ClearType::All))?;
        execute!(io::stdout(), cursor::MoveTo(5, 5))?;
        print!("ROUND COMPLETE");
        execute!(io::stdout(), cursor::MoveTo(5, 6))?;
        print!("Score: {} / {}", score, max_score);
        execute!(io::stdout(), cursor::MoveTo(5, 8))?;
        print!("Press Enter to continue or Esc to quit...");
        io::stdout().flush()?;

        loop {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Enter => break,
                    KeyCode::Esc => return Ok(false),
                    _ => {}
                }
            }
        }

        let acc = (score as f64 / max_score as f64) * 100.0;
        Ok(acc >= 80.0)
    }

    fn generate_stimulus(&mut self) -> SpatialStimulus {
        let l_idx = self.rng.range(0, 12);
        let letter = (b'A' + l_idx as u8) as char;

        let x = self.rng.range(0, 3);
        let y = self.rng.range(0, 3);
        let z = self.rng.range(0, 3);

        let c_idx = self.rng.range(1, 7);
        let color = match c_idx {
            1 => UIColor::Red,
            2 => UIColor::Green,
            3 => UIColor::Blue,
            4 => UIColor::Yellow,
            5 => UIColor::Cyan,
            6 => UIColor::Magenta,
            _ => UIColor::White,
        };

        SpatialStimulus { x, y, z, letter, color }
    }

    fn check_match(&self, history: &[SpatialStimulus], current: &SpatialStimulus) -> (bool, bool, bool) {
        if history.len() < self.n_level { return (false, false, false); }
        let target = &history[history.len() - self.n_level];

        let pos_match = target.x == current.x && target.y == current.y && target.z == current.z;
        let letter_match = target.letter == current.letter;
        let color_match = target.color == current.color;

        (pos_match, letter_match, color_match)
    }
}
