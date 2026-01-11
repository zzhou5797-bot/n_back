mod utils;
mod ui;
mod modes;
mod render_3d;

use crate::ui::TerminalUI;
use crate::utils::get_input;
use crate::modes::dual::DualGame;
use crate::modes::triple::TripleGame;
use crate::modes::quad::QuadGame;
use crate::modes::spatial_3d::Spatial3DGame;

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
        println!("          1. \x1b[36mPhase 1\x1b[0m: 基础 2× (Dual N-Back)");
        println!("          2. \x1b[35mPhase 2\x1b[0m: 进阶 3× (Triple)");
        println!("          3. \x1b[34mPhase 3\x1b[0m: 超频 4× (Quad)");
        println!("          4. \x1b[32mPhase 4\x1b[0m: 三维 3× (3D Spatial)");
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
            "2" => {
                // 进入 Phase 2
                let mut game = TripleGame::new(2);
                game.run();
            },
            "3" => {
                // 进入 Phase 3
                let mut game = QuadGame::new(2);
                game.run();
            },
            "4" => {
                // 进入 Phase 4
                let mut game = Spatial3DGame::new(2);
                game.run();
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
