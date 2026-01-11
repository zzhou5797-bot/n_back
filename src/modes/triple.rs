// src/modes/triple.rs
use crate::utils::{SimpleRng, get_input, wait_for_enter};
use std::io::{self, Write};
use crate::ui::{TerminalUI, Color};

#[derive(Clone, PartialEq, Debug)]
struct TripleStimulus {
    position: usize,
    letter: char,
    color: Color,
}

pub struct TripleGame {
    n_level: usize,
    target_n: usize,
    rng: SimpleRng,
}

impl TripleGame {
    pub fn new(start_n: usize) -> Self {
        TripleGame { n_level: start_n, target_n: 10, rng: SimpleRng::new() }
    }

    fn draw_ui(&self, s: &TripleStimulus, round: usize, total: usize) {
        TerminalUI::draw_triple_game(
            self.n_level,
            round,
            total,
            s.position,
            s.letter,
            s.color
        );
    }

    pub fn run(&mut self) {
        println!(">>> 进入模式: Phase 2 Triple N-Back <<<");
        println!("目标: 从 N={} 练到 N={}", self.n_level, self.target_n);
        wait_for_enter();

        loop {
            if self.n_level > self.target_n {
                println!("恭喜通关 Phase 2!");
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
        let mut history: Vec<TripleStimulus> = Vec::with_capacity(rounds);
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

    fn generate_stimulus(&mut self) -> TripleStimulus {
        let l_idx = self.rng.range(0, 12);
        let letter = (b'A' + l_idx as u8) as char;
        let position = self.rng.range(0, 9);

        // Random Color (excluding White usually, or including? Let's exclude White to make it vibrant, or include all)
        // range(0, 7) maps to enum variants.
        // 0: White, 1: Red, ... 6: Magenta
        let c_idx = self.rng.range(1, 7); // 1 to 6 (skip White/0 if we want color only)
        let color = match c_idx {
            1 => Color::Red,
            2 => Color::Green,
            3 => Color::Blue,
            4 => Color::Yellow,
            5 => Color::Cyan,
            6 => Color::Magenta,
            _ => Color::White,
        };

        TripleStimulus { position, letter, color }
    }

    fn check_match(&self, history: &[TripleStimulus], current: &TripleStimulus) -> (bool, bool, bool) {
        if history.len() < self.n_level { return (false, false, false); }
        let target = &history[history.len() - self.n_level];
        (
            target.position == current.position,
            target.letter == current.letter,
            target.color == current.color
        )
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
