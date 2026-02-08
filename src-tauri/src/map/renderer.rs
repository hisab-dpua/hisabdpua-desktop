//! Map renderer - Handle image generation and drawing

use crate::map::color::{RgbColor, VisibilityColors};
use image::{ImageBuffer, Rgba};
use std::io::Cursor;

#[derive(Debug)]
pub struct MapRenderer {
    width: u32,
    height: u32,
    pub vertical_stretch: f64,
    buffer: ImageBuffer<Rgba<u8>, Vec<u8>>,
}

impl MapRenderer {
    /// Create a new map renderer
    pub fn new(width: u32, height: u32) -> Self {
        Self::with_stretch(width, height, 1.5)
    }

    /// Create new renderer with custom stretch factor
    pub fn with_stretch(width: u32, height: u32, vertical_stretch: f64) -> Self {
        let buffer = ImageBuffer::new(width, height);
        Self {
            width,
            height,
            vertical_stretch,
            buffer,
        }
    }

    /// Get width
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Get height
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Convert longitude (-180 to +180) to x pixel coordinate
    pub fn lon_to_x(&self, lon: f64) -> i32 {
        let normalized = (lon + 180.0) % 360.0;
        let normalized = if normalized < 0.0 {
            normalized + 360.0
        } else {
            normalized
        };
        let scale = self.width as f64 / 360.0;
        (normalized * scale) as i32
    }

    /// Convert latitude (-90 to +90) to y pixel coordinate
    /// Same as world-map-outline.png: PNG TOP = North = lat=+90
    pub fn lat_to_y(&self, lat: f64) -> i32 {
        // Center lat=0 at y=height/2
        // Stretching factor applied to dy
        let center_y = self.height as f64 / 2.0;
        let scale = (self.height as f64 / 180.0) * self.vertical_stretch;
        let y = center_y - (lat * scale);
        y.round() as i32
    }

    /// Convert y coordinate to latitude
    pub fn y_to_lat(&self, y: i32) -> f64 {
        let center_y = self.height as f64 / 2.0;
        let scale = (self.height as f64 / 180.0) * self.vertical_stretch;
        (center_y - y as f64) / scale
    }

    /// Draw a pixel with color and alpha
    pub fn draw_pixel(&mut self, x: i32, y: i32, color: RgbColor, alpha: u8) {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            self.buffer
                .put_pixel(x as u32, y as u32, Rgba(color.to_rgba(alpha)));
        }
    }

    /// Draw a marker (diamond for naked eye) using Lat/Lon
    pub fn draw_diamond(&mut self, lon: f64, lat: f64, size: i32, color: RgbColor) {
        let xc = self.lon_to_x(lon);
        let yc = self.lat_to_y(lat);
        self.draw_diamond_pixel(xc, yc, size, color);
    }

    /// Draw a marker (diamond) at specific pixel coordinates
    pub fn draw_diamond_pixel(&mut self, xc: i32, yc: i32, size: i32, color: RgbColor) {
        for dy in -size..=size {
            let width = size - dy.abs();
            for dx in -width..=width {
                self.draw_pixel(xc + dx, yc + dy, color, 255);
            }
        }
    }

    /// Draw a marker (circle for telescope) using Lat/Lon
    pub fn draw_circle(&mut self, lon: f64, lat: f64, radius: i32, color: RgbColor) {
        let xc = self.lon_to_x(lon);
        let yc = self.lat_to_y(lat);
        self.draw_circle_pixel(xc, yc, radius, color);
    }

    /// Draw a marker (circle) at specific pixel coordinates
    pub fn draw_circle_pixel(&mut self, xc: i32, yc: i32, radius: i32, color: RgbColor) {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy <= radius * radius {
                    self.draw_pixel(xc + dx, yc + dy, color, 255);
                }
            }
        }
    }

    /// Convert x pixel coordinate to longitude
    pub fn x_to_lon(&self, x: i32) -> f64 {
        let scale = self.width as f64 / 360.0;
        let mut lon = (x as f64 / scale) - 180.0;

        // Normalize to [-180, 180)
        while lon >= 180.0 {
            lon -= 360.0;
        }
        while lon < -180.0 {
            lon += 360.0;
        }
        lon
    }

    /// Draw a simple bitmapped text (numbers only) with scaling
    pub fn draw_text(&mut self, x: i32, y: i32, text: &str, color: RgbColor, scale: i32) {
        let font: [[u8; 5]; 10] = [
            [0b111, 0b101, 0b101, 0b101, 0b111], // 0
            [0b010, 0b010, 0b010, 0b010, 0b010], // 1
            [0b111, 0b001, 0b111, 0b100, 0b111], // 2
            [0b111, 0b001, 0b111, 0b001, 0b111], // 3
            [0b101, 0b101, 0b111, 0b001, 0b001], // 4
            [0b111, 0b100, 0b111, 0b001, 0b111], // 5
            [0b111, 0b100, 0b111, 0b101, 0b111], // 6
            [0b111, 0b001, 0b001, 0b001, 0b001], // 7
            [0b111, 0b101, 0b111, 0b101, 0b111], // 8
            [0b111, 0b101, 0b111, 0b001, 0b111], // 9
        ];

        let mut curr_x = x;
        for c in text.chars() {
            if let Some(digit) = c.to_digit(10) {
                let bitmap = font[digit as usize];
                for row in 0..5 {
                    for col in 0..3 {
                        if (bitmap[row] >> (2 - col)) & 1 == 1 {
                            // Scale by drawing multiple pixels
                            for sy in 0..scale {
                                for sx in 0..scale {
                                    self.draw_pixel(
                                        curr_x + (col as i32 * scale) + sx,
                                        y + (row as i32 * scale) + sy,
                                        color,
                                        255,
                                    );
                                }
                            }
                        }
                    }
                }
                curr_x += (3 * scale) + scale; // 3 pixels wide + 1 pixel space, all scaled
            } else if c == '.' {
                for sy in 0..scale {
                    for sx in 0..scale {
                        self.draw_pixel(
                            curr_x + (1 * scale) + sx,
                            y + (4 * scale) + sy,
                            color,
                            255,
                        );
                    }
                }
                curr_x += 3 * scale;
            } else if c == '-' {
                for col in 0..3 {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            self.draw_pixel(
                                curr_x + (col as i32 * scale) + sx,
                                y + (2 * scale) + sy,
                                color,
                                255,
                            );
                        }
                    }
                }
                curr_x += 4 * scale;
            } else if c == 'h' || c == 'H' {
                // Simple 'h' bitmap
                let h_bitmap = [0b100, 0b100, 0b111, 0b101, 0b101];
                for row in 0..5 {
                    for col in 0..3 {
                        if (h_bitmap[row] >> (2 - col)) & 1 == 1 {
                            for sy in 0..scale {
                                for sx in 0..scale {
                                    self.draw_pixel(
                                        curr_x + (col as i32 * scale) + sx,
                                        y + (row as i32 * scale) + sy,
                                        color,
                                        255,
                                    );
                                }
                            }
                        }
                    }
                }
                curr_x += 4 * scale;
            } else {
                curr_x += 4 * scale; // Space
            }
        }
    }

    /// Export image as PNG bytes
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        let mut bytes: Vec<u8> = Vec::new();
        let mut cursor = Cursor::new(&mut bytes);
        self.buffer
            .write_to(&mut cursor, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        Ok(bytes)
    }
}
