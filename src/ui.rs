// src/ui.rs
use crate::utils::clear_screen;
use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    White,
    Red,
    Green,
    Blue,
    Yellow,
    Cyan,
    Magenta,
}

impl Color {
    pub fn to_ansi_bg(&self) -> &'static str {
        match self {
            Color::White => "47",
            Color::Red => "41",
            Color::Green => "42",
            Color::Blue => "44",
            Color::Yellow => "43",
            Color::Cyan => "46",
            Color::Magenta => "45",
        }
    }
}

pub struct TerminalUI;

impl TerminalUI {
    pub fn init_terminal() {
        print!("\x1b[?1049h\x1b[?25l");
        io::stdout().flush().unwrap();
    }

    pub fn restore_terminal() {
        print!("\x1b[?1049l\x1b[?25h");
        io::stdout().flush().unwrap();
    }

    fn draw_grid(indent: &str, pos: usize, letter: char, bg_code: &str) {
        for row in 0..3 {
            for line in 0..3 {
                print!("{}", indent);
                for col in 0..3 {
                    let idx = row * 3 + col;
                    if idx == pos {
                        if line == 1 {
                            print!("\x1b[1;30;{}m   {}   \x1b[0m", bg_code, letter);
                        } else {
                            print!("\x1b[{}m       \x1b[0m", bg_code);
                        }
                    } else {
                        if line == 1 {
                            print!("\x1b[90m   ·   \x1b[0m");
                        } else {
                            print!("       ");
                        }
                    }
                    print!("  ");
                }
                println!();
            }
            println!();
        }
    }

    fn draw_header(indent: &str, title: &str, n_level: usize, round: usize, total: usize) {
        println!("{}┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓", indent);
        println!("{}┃  {:<20}  |  Level: \x1b[1;33m{}-Back\x1b[0m ┃", indent, title, n_level);
        println!("{}┃  Round: {:2}/{}             |  Status: ACTIVE  ┃", indent, round, total);
        println!("{}┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛", indent);
        println!();
    }

    pub fn draw_game(n_level: usize, round: usize, total: usize, pos: usize, letter: char, color: Color) {
        clear_screen();
        for _ in 0..5 { println!(); }
        let indent = "          ";

        Self::draw_header(indent, "PHASE 1: DUAL", n_level, round, total);
        Self::draw_grid(indent, pos, letter, color.to_ansi_bg());

        println!("{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━", indent);
        println!("{}  匹配指令: [\x1b[1;32m p \x1b[0m]位置  [\x1b[1;32m l \x1b[0m]字母  [回车]跳过", indent);
        println!("{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━", indent);
        print!("{}指令输入 >> ", indent);
        io::stdout().flush().unwrap();
    }

    pub fn draw_triple_game(n_level: usize, round: usize, total: usize, pos: usize, letter: char, color: Color) {
        clear_screen();
        for _ in 0..5 { println!(); }
        let indent = "          ";

        Self::draw_header(indent, "PHASE 2: TRIPLE", n_level, round, total);
        Self::draw_grid(indent, pos, letter, color.to_ansi_bg());

        println!("{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━", indent);
        println!("{}  匹配指令: [p]位置 [l]字母 [\x1b[1;35m c \x1b[0m]颜色", indent);
        println!("{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━", indent);
        print!("{}指令输入 >> ", indent);
        io::stdout().flush().unwrap();
    }

    pub fn draw_quad_game(n_level: usize, round: usize, total: usize, pos: usize, letter: char, color: Color, number: usize) {
        clear_screen();
        for _ in 0..4 { println!(); }
        let indent = "          ";

        Self::draw_header(indent, "PHASE 3: QUAD", n_level, round, total);

        println!("{}      \x1b[1;36m>>> NUMBER STREAM: [ {} ] <<<\x1b[0m", indent, number);
        println!();

        Self::draw_grid(indent, pos, letter, color.to_ansi_bg());

        println!("{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━", indent);
        println!("{}  指令: [p]位置 [l]字母 [c]颜色 [\x1b[1;36m n \x1b[0m]数字", indent);
        println!("{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━", indent);
        print!("{}指令输入 >> ", indent);
        io::stdout().flush().unwrap();
    }

    // Legacy 3D drawing removed as it's replaced by src/render_3d.rs logic in the game loop
    // But we might want to keep a fallback or just remove it to clean up.
    // I will remove it to avoid confusion since the mode now handles its own drawing.

    pub fn draw_summary(n_level: usize, score: usize, max: usize) -> bool {
        let acc = (score as f64 / max as f64) * 100.0;
        let passed = acc >= 80.0;

        clear_screen();
        for _ in 0..8 { println!(); }
        let indent = "                ";

        println!("{}\x1b[1;37;44m  SESSION COMPLETE  \x1b[0m", indent);
        println!("{}━━━━━━━━━━━━━━━━━━━━", indent);
        println!("{}目标层级: {}-Back", indent, n_level);
        println!("{}最终得分: {} / {}", indent, score, max);
        
        if passed {
            println!("{}准确率: \x1b[1;32m{:.1}%\x1b[0m (通过)", indent, acc);
        } else {
            println!("{}准确率: \x1b[1;31m{:.1}%\x1b[0m (未通过)", indent, acc);
        }
        println!("{}━━━━━━━━━━━━━━━━━━━━", indent);
        
        if passed {
            println!("{}\x1b[5;32m>>> 授权晋级 <<<\x1b[0m", indent);
        } else {
            println!("{}\x1b[33m>>> 维持训练 <<<\x1b[0m", indent);
        }
        
        println!("\n{}按回车键返回菜单...", indent);
        let mut _s = String::new();
        io::stdin().read_line(&mut _s).unwrap();
        
        passed
    }
}
