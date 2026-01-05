// src/utils.rs
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    pub fn new() -> Self {
        let start = SystemTime::now();
        let since_epoch = start.duration_since(UNIX_EPOCH).unwrap_or_default();
        SimpleRng { state: since_epoch.as_nanos() as u64 }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state
    }

    pub fn range(&mut self, start: usize, end: usize) -> usize {
        let range = (end - start) as u64;
        let r = (self.next_u64() % range) as usize;
        start + r
    }
}

pub fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).unwrap_or_default();
    buffer.trim().to_string()
}

pub fn wait_for_enter() {
    print!("按回车键继续...");
    io::stdout().flush().unwrap();
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).unwrap_or_default();
}

pub fn clear_screen() {
    print!("\x1b[2J\x1b[H"); 
    io::stdout().flush().unwrap();
}

// src/utils.rs

// ... 保持原有代码 ...

/// 进入全屏模式 (开启备用屏幕)
pub fn enter_full_screen() {
    print!("\x1b[?1049h");
    io::stdout().flush().unwrap();
}

/// 退出全屏模式 (返回主屏幕)
pub fn exit_full_screen() {
    print!("\x1b[?1049l");
    io::stdout().flush().unwrap();
}

/// 隐藏光标 (增强沉浸感)
pub fn hide_cursor() {
    print!("\x1b[?25l");
    io::stdout().flush().unwrap();
}

/// 显示光标
pub fn show_cursor() {
    print!("\x1b[?25h");
    io::stdout().flush().unwrap();
}