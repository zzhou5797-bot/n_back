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
