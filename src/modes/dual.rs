// src/modes/dual.rs
use crate::utils::{SimpleRng, get_input, wait_for_enter};
use std::io::{self, Write};
use crate::ui::{TerminalUI, Color};

#[derive(Clone, PartialEq, Debug)]
struct DualStimulus {
    position: usize,
    letter: char,
}

pub struct DualGame {
    n_level: usize,
    target_n: usize,
    rng: SimpleRng,
}

impl DualGame {
    pub fn new(start_n: usize) -> Self {
        DualGame { n_level: start_n, target_n: 10, rng: SimpleRng::new() }
    }

    fn draw_ui(&self, s: &DualStimulus, round: usize, total: usize) {
        // 现在的全屏 UI 统一使用这个函数
        TerminalUI::draw_game(
            self.n_level, 
            round, 
            total, 
            s.position, 
            s.letter,
            Color::White
        );
    }

    pub fn run(&mut self) {
        println!(">>> 进入模式: 基础 Dual N-Back <<<");
        println!("目标: 从 N={} 练到 N={}", self.n_level, self.target_n);
        wait_for_enter();

        loop {
            if self.n_level > self.target_n {
                println!("恭喜通关 Phase 1!");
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
        let mut history: Vec<DualStimulus> = Vec::with_capacity(rounds);
        let mut score = 0;
        let max_score = rounds * 2;

        for i in 1..=rounds {
            let current = self.generate_stimulus();
            self.draw_ui(&current, i, rounds);

            let (match_p, match_l) = self.check_match(&history, &current);
            let (input_p, input_l) = self.get_player_choice();

            let mut mistakes = Vec::new();
            if input_p == match_p { score += 1; } else { mistakes.push("位置错误"); }
            if input_l == match_l { score += 1; } else { mistakes.push("字母错误"); }

            if mistakes.is_empty() { print!(" ✅"); } else { print!(" ❌"); }
            io::stdout().flush().unwrap();

            history.push(current);
        }

        self.show_summary(score, max_score)
    }

    fn generate_stimulus(&mut self) -> DualStimulus {
        let l_idx = self.rng.range(0, 12);
        let letter = (b'A' + l_idx as u8) as char;
        let position = self.rng.range(0, 9);
        DualStimulus { position, letter }
    }

    fn check_match(&self, history: &[DualStimulus], current: &DualStimulus) -> (bool, bool) {
        if history.len() < self.n_level { return (false, false); }
        let target = &history[history.len() - self.n_level];
        (target.position == current.position, target.letter == current.letter)
    }

    fn get_player_choice(&self) -> (bool, bool) {
        let input = get_input("\n输入 (p/l): ").to_lowercase();
        (input.contains('p'), input.contains('l'))
    }

    fn show_summary(&self, score: usize, max: usize) -> bool {
        // 使用 ui.rs 提供的带全屏美化和“按回车返回”功能的总结页
        TerminalUI::draw_summary(self.n_level, score, max)
    }
}