use std::time::{SystemTime, UNIX_EPOCH};

pub struct SimpleRng { state: u64 }

impl SimpleRng {
    pub fn new() -> Self {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
        Self { state: nanos ^ 0xdeadbeefcafe }
    }
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state
    }
    pub fn range(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StimColor { Red, Green, Blue, Yellow, Cyan, Magenta }

impl StimColor {
    pub fn random(rng: &mut SimpleRng) -> Self {
        match rng.range(6) {
            0 => Self::Red, 1 => Self::Green, 2 => Self::Blue,
            3 => Self::Yellow, 4 => Self::Cyan, _ => Self::Magenta,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameMode { Dual, Triple, Quad, Spatial3D }

#[derive(Clone, Debug)]
pub struct Stimulus {
    pub position: usize,   // 0..9 for 3x3 grid
    pub letter: char,
    pub color: StimColor,
    pub number: usize,     // 1..9
    pub x: usize, pub y: usize, pub z: usize, // for 3D (0..3 each)
}

impl Stimulus {
    pub fn generate(rng: &mut SimpleRng) -> Self {
        let position = rng.range(9);
        let letter = (b'A' + rng.range(12) as u8) as char;
        let color = StimColor::random(rng);
        let number = rng.range(9) + 1;
        let x = position % 3;
        let y = position / 3;
        let z = rng.range(3);
        Self { position, letter, color, number, x, y, z }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Response {
    pub position: bool,
    pub letter: bool,
    pub color: bool,
    pub number: bool,
}

pub struct GameSession {
    pub mode: GameMode,
    pub n_level: usize,
    pub rounds: Vec<Stimulus>,
    pub current_round: usize,
    pub history: Vec<Stimulus>,
    pub scores: Vec<(Response, Response)>, // (correct, player)
}

impl GameSession {
    pub fn new(mode: GameMode, n_level: usize) -> Self {
        let mut rng = SimpleRng::new();
        let total = 20 + n_level * 2;
        let rounds = (0..total).map(|_| Stimulus::generate(&mut rng)).collect();
        Self { mode, n_level, rounds, current_round: 0, history: Vec::new(), scores: Vec::new() }
    }

    pub fn total_rounds(&self) -> usize { self.rounds.len() }
    pub fn current_stimulus(&self) -> Option<&Stimulus> { self.rounds.get(self.current_round) }
    pub fn is_done(&self) -> bool { self.current_round >= self.rounds.len() }

    fn correct_match(&self, stim: &Stimulus) -> Response {
        let n = self.n_level;
        if self.history.len() < n { return Response::default(); }
        let t = &self.history[self.history.len() - n];
        let pos_match = match self.mode {
            GameMode::Spatial3D => t.x == stim.x && t.y == stim.y && t.z == stim.z,
            _ => t.position == stim.position,
        };
        Response {
            position: pos_match,
            letter: t.letter == stim.letter,
            color: t.color == stim.color,
            number: t.number == stim.number,
        }
    }

    pub fn advance(&mut self, player: Response) {
        if let Some(stim) = self.rounds.get(self.current_round).cloned() {
            let correct = self.correct_match(&stim);
            self.scores.push((correct, player));
            self.history.push(stim);
        }
        self.current_round += 1;
    }

    pub fn calculate_score(&self) -> (usize, usize) {
        let dims: usize = match self.mode {
            GameMode::Dual => 2,
            GameMode::Triple | GameMode::Spatial3D => 3,
            GameMode::Quad => 4,
        };
        let max = self.rounds.len() * dims;
        let mut score = 0usize;
        for (correct, player) in &self.scores {
            match self.mode {
                GameMode::Dual => {
                    if correct.position == player.position { score += 1; }
                    if correct.letter == player.letter { score += 1; }
                }
                GameMode::Triple | GameMode::Spatial3D => {
                    if correct.position == player.position { score += 1; }
                    if correct.letter == player.letter { score += 1; }
                    if correct.color == player.color { score += 1; }
                }
                GameMode::Quad => {
                    if correct.position == player.position { score += 1; }
                    if correct.letter == player.letter { score += 1; }
                    if correct.color == player.color { score += 1; }
                    if correct.number == player.number { score += 1; }
                }
            }
        }
        (score, max)
    }

    pub fn passed(&self) -> bool {
        let (s, m) = self.calculate_score();
        m > 0 && s as f64 / m as f64 >= 0.8
    }
}
