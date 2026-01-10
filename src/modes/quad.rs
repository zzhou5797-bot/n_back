// src/modes/quad.rs
use crate::utils::{SimpleRng, get_input, wait_for_enter};
use std::io::{self, Write};
use crate::ui::{TerminalUI, Color};

#[derive(Clone, PartialEq, Debug)]
struct QuadStimulus {
    position: usize,
    letter: char,
    color: Color,
    number: usize,
}

pub struct QuadGame {
    n_level: usize,
    target_n: usize,
    rng: SimpleRng,
}

impl QuadGame {
    pub fn new(start_n: usize) -> Self {
        QuadGame { n_level: start_n, target_n: 10, rng: SimpleRng::new() }
    }

    fn draw_ui(&self, s: &QuadStimulus, round: usize, total: usize) {
        TerminalUI::draw_quad_game(
            self.n_level,
            round,
            total,
            s.position,
            s.letter,
            s.color,
            s.number
        );
    }

    pub fn run(&mut self) {
        println!(">>> 进入模式: Phase 3 Quad N-Back <<<");
        println!("目标: 从 N={} 练到 N={}", self.n_level, self.target_n);
        wait_for_enter();

        loop {
            if self.n_level > self.target_n {
                println!("恭喜通关 Phase 3!");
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
        let mut history: Vec<QuadStimulus> = Vec::with_capacity(rounds);
        let mut score = 0;
        let max_score = rounds * 4; // Position + Letter + Color + Number

        for i in 1..=rounds {
            let current = self.generate_stimulus();
            self.draw_ui(&current, i, rounds);

            let (match_p, match_l, match_c, match_n) = self.check_match(&history, &current);
            let (input_p, input_l, input_c, input_n) = self.get_player_choice();

            let mut mistakes = Vec::new();
            if input_p == match_p { score += 1; } else { mistakes.push("位置"); }
            if input_l == match_l { score += 1; } else { mistakes.push("字母"); }
            if input_c == match_c { score += 1; } else { mistakes.push("颜色"); }
            if input_n == match_n { score += 1; } else { mistakes.push("数字"); }

            if mistakes.is_empty() { print!(" ✅"); } else { print!(" ❌"); }
            io::stdout().flush().unwrap();

            history.push(current);
        }

        self.show_summary(score, max_score)
    }

    fn generate_stimulus(&mut self) -> QuadStimulus {
        let l_idx = self.rng.range(0, 12);
        let letter = (b'A' + l_idx as u8) as char;
        let position = self.rng.range(0, 9);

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

        // Random Number (0-9)
        let number = self.rng.range(0, 10);

        QuadStimulus { position, letter, color, number }
    }

    fn check_match(&self, history: &[QuadStimulus], current: &QuadStimulus) -> (bool, bool, bool, bool) {
        if history.len() < self.n_level { return (false, false, false, false); }
        let target = &history[history.len() - self.n_level];
        (
            target.position == current.position,
            target.letter == current.letter,
            target.color == current.color,
            target.number == current.number
        )
    }

    fn get_player_choice(&self) -> (bool, bool, bool, bool) {
        let input = get_input("\n输入 (p/l/c/n): ").to_lowercase();
        (
            input.contains('p'),
            input.contains('l'),
            input.contains('c'),
            input.contains('n')
        )
    }

    fn show_summary(&self, score: usize, max: usize) -> bool {
        TerminalUI::draw_summary(self.n_level, score, max)
    }
}
