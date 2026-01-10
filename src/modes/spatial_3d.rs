// src/modes/spatial_3d.rs
use crate::utils::{SimpleRng, get_input, wait_for_enter};
use std::io::{self, Write};
use crate::ui::{TerminalUI, Color};

#[derive(Clone, PartialEq, Debug)]
struct SpatialStimulus {
    x: usize,
    y: usize,
    z: usize,
    letter: char,
    color: Color,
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

    fn draw_ui(&self, s: &SpatialStimulus, round: usize, total: usize) {
        TerminalUI::draw_3d_game(
            self.n_level,
            round,
            total,
            s.x,
            s.y,
            s.z,
            s.letter,
            s.color
        );
    }

    pub fn run(&mut self) {
        println!(">>> 进入模式: Phase 4 3D Spatial N-Back <<<");
        println!("目标: 从 N={} 练到 N={}", self.n_level, self.target_n);
        println!("注意: 必须同时匹配 x, y, z 三维坐标完全一致才算位置匹配 (p)。");
        wait_for_enter();

        loop {
            if self.n_level > self.target_n {
                println!("恭喜通关 Phase 4 (3D)!");
                break;
            }

            let passed = self.play_round();

            if passed {
                println!("\n>>> 晋级! N 提升至 {} <<<", self.n_level + 1);
                self.n_level += 1;
            } else {
                println!("\n>>> 保持当前难度 N={} <<<", self.n_level);
            }

            let choice = get_input("\n继续下一轮吗? (y/n): ");
            if choice.to_lowercase() == "n" {
                break;
            }
        }
    }

    fn play_round(&mut self) -> bool {
        let rounds = 20 + (self.n_level * 2);
        let mut history: Vec<SpatialStimulus> = Vec::with_capacity(rounds);
        let mut score = 0;
        let max_score = rounds * 3; // Position + Letter + Color

        for i in 1..=rounds {
            let current = self.generate_stimulus();
            self.draw_ui(&current, i, rounds);

            let (match_p, match_l, match_c) = self.check_match(&history, &current);
            let (input_p, input_l, input_c) = self.get_player_choice();

            let mut mistakes = Vec::new();
            if input_p == match_p { score += 1; } else { mistakes.push("位置"); }
            if input_l == match_l { score += 1; } else { mistakes.push("字母"); }
            if input_c == match_c { score += 1; } else { mistakes.push("颜色"); }

            if mistakes.is_empty() { print!(" ✅"); } else { print!(" ❌"); }
            io::stdout().flush().unwrap();

            history.push(current);
        }

        self.show_summary(score, max_score)
    }

    fn generate_stimulus(&mut self) -> SpatialStimulus {
        let l_idx = self.rng.range(0, 12);
        let letter = (b'A' + l_idx as u8) as char;

        // 3D Grid: 3x3x3
        let x = self.rng.range(0, 3);
        let y = self.rng.range(0, 3);
        let z = self.rng.range(0, 3);

        // Random Color (1-6)
        let c_idx = self.rng.range(1, 7);
        let color = match c_idx {
            1 => Color::Red,
            2 => Color::Green,
            3 => Color::Blue,
            4 => Color::Yellow,
            5 => Color::Cyan,
            6 => Color::Magenta,
            _ => Color::White,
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

    fn get_player_choice(&self) -> (bool, bool, bool) {
        let input = get_input("\n输入 (p/l/c): ").to_lowercase();
        (
            input.contains('p'),
            input.contains('l'),
            input.contains('c')
        )
    }

    fn show_summary(&self, score: usize, max: usize) -> bool {
        TerminalUI::draw_summary(self.n_level, score, max)
    }
}
