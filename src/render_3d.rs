// src/render_3d.rs
use std::f64::consts::PI;
use crossterm::{
    cursor,
    style::{self, Color, Stylize},
    queue,
    terminal,
};
use std::io::{self, Write};

#[derive(Clone, Copy, Debug)]
pub struct Point3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Point3D {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Rotate around Y axis (azimuth) and X axis (elevation)
    pub fn rotate(&self, angle_y: f64, angle_x: f64) -> Point3D {
        // Rotate around Y (Azimuth)
        let cos_y = angle_y.cos();
        let sin_y = angle_y.sin();
        let x1 = self.x * cos_y - self.z * sin_y;
        let z1 = self.x * sin_y + self.z * cos_y;

        // Rotate around X (Elevation)
        let cos_x = angle_x.cos();
        let sin_x = angle_x.sin();
        let y2 = self.y * cos_x - z1 * sin_x;
        let z2 = self.y * sin_x + z1 * cos_x;

        Point3D::new(x1, y2, z2)
    }

    /// Project to 2D screen coordinates
    /// simple orthographic-like projection with perspective factor
    pub fn project(&self, width: u16, height: u16, scale: f64) -> (u16, u16) {
        let center_x = width as f64 / 2.0;
        let center_y = height as f64 / 2.0;

        // Z-depth effect (simple perspective)
        let depth = 4.0; // Camera distance approximation
        let z_factor = 1.0 / (depth - self.z * 0.2);

        let px = center_x + (self.x * scale * z_factor * 2.0); // * 2.0 for char aspect ratio correction
        let py = center_y - (self.y * scale * z_factor);

        (px as u16, py as u16)
    }
}

pub struct CubeRenderer {
    pub angle_y: f64, // Horizontal rotation
    pub angle_x: f64, // Vertical rotation
}

impl CubeRenderer {
    pub fn new() -> Self {
        Self {
            angle_y: PI / 4.0, // Initial 45 degrees
            angle_x: PI / 6.0, // Initial 30 degrees
        }
    }

    pub fn draw(&self, target_pos: Option<(usize, usize, usize)>, target_char: char, target_color: crate::ui::Color) -> io::Result<()> {
        let mut stdout = io::stdout();
        let (cols, rows) = terminal::size()?;

        // Offset center to make room for UI
        // Actually, let's just use the center of the screen

        // 1. Calculate Grid Points
        // 3x3x3 grid centered at (0,0,0)
        // Coords range from -1.0 to 1.0
        let mut points = Vec::new();
        for z in 0..3 {
            for y in 0..3 {
                for x in 0..3 {
                    // Map 0..2 to -1.0..1.0
                    let px = x as f64 - 1.0;
                    let py = y as f64 - 1.0;
                    let pz = z as f64 - 1.0;
                    points.push(Point3D::new(px, py, pz));
                }
            }
        }

        // Draw Axes (Origin to +Direction)
        let axes = [
            (Point3D::new(0.0, 0.0, 0.0), Point3D::new(1.5, 0.0, 0.0), Color::Red, "X"),
            (Point3D::new(0.0, 0.0, 0.0), Point3D::new(0.0, 1.5, 0.0), Color::Green, "Y"),
            (Point3D::new(0.0, 0.0, 0.0), Point3D::new(0.0, 0.0, 1.5), Color::Blue, "Z"),
        ];

        // Draw Lines (Wireframe) - Naive approach: draw lines between neighbors?
        // Or just draw points for transparency?
        // User asked for "Transparent 3x3 Cube".
        // Let's draw dots for all nodes, and maybe faint lines for the bounding box.

        // Drawing
        // We need to clear the drawing area or the whole screen.
        // Since we are in an interactive loop, we might want to just clear.
        // But `TerminalUI::draw_game` clears everything. Let's assume we handle clearing outside or here.
        // Let's clear here for simplicity of the "scene".
        // queue!(stdout, terminal::Clear(terminal::ClearType::All))?;
        // NOTE: If we clear all, we lose the UI headers. We should probably only draw over.
        // But for smooth rotation, we need to clear.

        // Scale factor based on terminal size
        let scale = rows.min(cols / 2) as f64 * 0.3;

        // Draw Axes first
        for (start, end, color, label) in axes.iter() {
            // Simple line drawing (interpolation)
            let steps = 10;
            for i in 0..=steps {
                let t = i as f64 / steps as f64;
                let p = Point3D::new(
                    start.x + (end.x - start.x) * t,
                    start.y + (end.y - start.y) * t,
                    start.z + (end.z - start.z) * t,
                );
                let rot_p = p.rotate(self.angle_y, self.angle_x);
                let (sc_x, sc_y) = rot_p.project(cols, rows, scale);

                if sc_x < cols && sc_y < rows {
                    queue!(stdout, cursor::MoveTo(sc_x, sc_y), style::PrintStyledContent(".".with(*color)))?;
                }
            }
            // Label
            let rot_end = end.rotate(self.angle_y, self.angle_x);
            let (lx, ly) = rot_end.project(cols, rows, scale);
            if lx < cols && ly < rows {
                queue!(stdout, cursor::MoveTo(lx, ly), style::PrintStyledContent(label.with(*color).bold()))?;
            }
        }

        // Draw Grid Points
        for (i, p) in points.iter().enumerate() {
            let rot_p = p.rotate(self.angle_y, self.angle_x);
            let (sc_x, sc_y) = rot_p.project(cols, rows, scale);

            if sc_x < cols && sc_y < rows {
                // Determine if this point is the target
                // idx = z * 9 + y * 3 + x
                // But we generated loops: z, then y, then x.
                // i increments by 1 for each x.
                let p_z = i / 9;
                let p_y = (i % 9) / 3;
                let p_x = i % 3;

                let is_target = if let Some((tx, ty, tz)) = target_pos {
                    tx == p_x && ty == p_y && tz == p_z
                } else {
                    false
                };

                if is_target {
                    // Draw Active Cell
                    let ansi_color = match target_color {
                        crate::ui::Color::Red => Color::Red,
                        crate::ui::Color::Green => Color::Green,
                        crate::ui::Color::Blue => Color::Blue,
                        crate::ui::Color::Yellow => Color::Yellow,
                        crate::ui::Color::Cyan => Color::Cyan,
                        crate::ui::Color::Magenta => Color::Magenta,
                        _ => Color::White,
                    };

                    queue!(stdout, cursor::MoveTo(sc_x, sc_y), style::PrintStyledContent(target_char.to_string().with(Color::Black).on(ansi_color)))?;
                } else {
                    // Draw Passive Cell
                    queue!(stdout, cursor::MoveTo(sc_x, sc_y), style::PrintStyledContent("·".grey()))?;
                }
            }
        }

        // Draw some wireframe edges (optional, for "transparency")
        // Maybe just the outer box?
        // Let's skip for now to keep it clean, the grid of dots is the "cube".

        stdout.flush()?;
        Ok(())
    }
}
