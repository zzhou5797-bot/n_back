// src/ui.rs
use crate::utils::clear_screen;
use std::io::{self, Write};

pub struct TerminalUI;

impl TerminalUI {
    /// 开启全屏模式与隐藏光标
    pub fn init_terminal() {
        // \x1b[?1049h: 进入备用屏幕
        // \x1b[?25l: 隐藏光标
        print!("\x1b[?1049h\x1b[?25l");
        io::stdout().flush().unwrap();
    }

    /// 关闭全屏模式与恢复光标
    pub fn restore_terminal() {
        // \x1b[?1049l: 回到主屏幕
        // \x1b[?25h: 显示光标
        print!("\x1b[?1049l\x1b[?25h");
        io::stdout().flush().unwrap();
    }

    /// 核心渲染函数：九宫格居中显示
    pub fn draw_game(n_level: usize, round: usize, total: usize, pos: usize, letter: char) {
        clear_screen();

        // 1. 垂直居中：根据常规终端高度打印空行（约 5 行）
        for _ in 0..5 { println!(); }

        // 2. 顶部信息栏（居中缩进）
        let indent = "          "; // 基础左缩进
        println!("{}┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓", indent);
        println!("{}┃  PHASE 1: DUAL N-BACK  |  Level: \x1b[1;33m{}-Back\x1b[0m ┃", indent, n_level);
        println!("{}┃  Round: {:2}/{}             |  Status: ACTIVE  ┃", indent, round, total);
        println!("{}┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛", indent);
        println!();

        // 3. 绘制九宫格
        for row in 0..3 {
            for line in 0..3 {
                print!("{}", indent); // 左侧缩进
                for col in 0..3 {
                    let idx = row * 3 + col;
                    if idx == pos {
                        // 目标单元格：白色背景，黑色加粗文字
                        if line == 1 {
                            print!("\x1b[1;30;47m   {}   \x1b[0m", letter);
                        } else {
                            print!("\x1b[47m       \x1b[0m");
                        }
                    } else {
                        // 普通单元格：浅灰色点状背景
                        if line == 1 {
                            print!("\x1b[90m   ·   \x1b[0m");
                        } else {
                            print!("       ");
                        }
                    }
                    print!("  "); // 单元格间距
                }
                println!();
            }
            println!(); // 单元格行间距
        }

        // 4. 底部指令栏
        println!("{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━", indent);
        println!("{}  匹配指令: [\x1b[1;32m p \x1b[0m]位置  [\x1b[1;32m l \x1b[0m]字母  [回车]跳过", indent);
        println!("{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━", indent);
        print!("{}指令输入 >> ", indent);
        io::stdout().flush().unwrap();
    }

    /// 结算页面的全屏渲染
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