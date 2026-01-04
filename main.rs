// src/main.rs
mod utils;
mod ui;
mod modes;

use crate::ui::TerminalUI;
use crate::utils::get_input;
use crate::modes::dual::DualGame;

fn main() {
    // 1. 程序启动：开启全屏备用屏幕，隐藏光标
    // 这会让你的终端像 Vim 一样进入独占界面
    TerminalUI::init_terminal();

    loop {
        // 2. 渲染主菜单
        // 由于处于全屏模式，我们手动增加一些缩进使其看起来在中间
        crate::utils::clear_screen();
        println!("\n\n\n\n");
        println!("          \x1b[1;36m┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓\x1b[0m");
        println!("          \x1b[1;36m┃     BRAIN OVERCLOCK PROTOCOL       ┃\x1b[0m");
        println!("          \x1b[1;36m┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛\x1b[0m");
        println!("\n");
        println!("          1. Phase 1: 基础 2× (Dual N-Back)");
        println!("          2. Phase 2: 进阶 3× (Triple) [锁定]");
        println!("          3. Phase 3: 超频 4× (Quad)   [锁定]");
        println!("          4. Phase 6: 量子模式 (Quantum) [锁定]");
        println!("\n");
        println!("          q. 退出程序 (Exit)");
        println!("\n          ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

        let choice = get_input("          选择模块 >> ");

        match choice.trim() {
            "1" => {
                // 进入 Phase 1，默认从 2-Back 开始
                let mut game = DualGame::new(2);
                game.run();
            },
            "2" | "3" | "4" => {
                println!("\n          \x1b[33m[!] 该模块尚未加载。请先完成 Phase 1 10-Back。 \x1b[0m");
                crate::utils::wait_for_enter();
            },
            "q" => {
                break;
            },
            _ => {
                println!("\n          \x1b[31m[!] 无效指令。\x1b[0m");
                crate::utils::wait_for_enter();
            }
        }
    }

    // 3. 程序彻底退出：关闭备用屏幕，恢复光标
    // 这一步非常重要，否则你的终端可能会因为没恢复而看起来“坏掉了”
    TerminalUI::restore_terminal();
    println!("训练协议已安全终止。");
}