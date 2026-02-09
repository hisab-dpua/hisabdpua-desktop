//! Color definitions for visibility map

/// Visibility result code based on Yallop/Odeh criteria
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum VisibilityCode {
    A, // Easily visible
    B, // Visible under perfect conditions
    C, // Needs optical aid
    D, // Needs optical aid (harder)
    E, // Not visible with telescope
    F, // Not visible
    G, // Sunset before new moon
    H, // No sun/moon rise/set
    I, // Moonset before sunset
    J, // Combined G+I
}

impl VisibilityCode {
    /// Convert visibility code to human-readable description
    pub fn description(&self) -> &'static str {
        match self {
            VisibilityCode::A => "Easily visible to the naked eye",
            VisibilityCode::B => "Visible under perfect conditions",
            VisibilityCode::C => "May need optical aid to find crescent",
            VisibilityCode::D => "Will need optical aid to find crescent",
            VisibilityCode::E => "Crescent not visible with telescope",
            VisibilityCode::F => "Not visible",
            VisibilityCode::G => "Sunset occurs before new moon",
            VisibilityCode::H => "No sun/moon rise or set found",
            VisibilityCode::I => "Moonset occurs before sunset",
            VisibilityCode::J => "Combined: sunset before new moon and moonset before sunset",
        }
    }
}

/// RGB color structure
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RgbColor(pub u8, pub u8, pub u8);

impl RgbColor {
    /// Create new RGB color
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self(r, g, b)
    }

    /// Convert to RGBA bytes
    pub fn to_rgba(self, alpha: u8) -> [u8; 4] {
        [self.0, self.1, self.2, alpha]
    }
}

/// Color definitions for visibility map
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VisibilityColors {
    pub a_easily: RgbColor,        // A - Easily visible (green)
    pub b_perfect: RgbColor,       // B - Perfect conditions (light green)
    pub c_optical: RgbColor,       // C - Needs optical aid (yellow-green)
    pub d_optical_hard: RgbColor,  // D - Needs optical aid harder (yellow)
    pub e_not_telescope: RgbColor, // E - Not visible with telescope (orange)
    pub f_not_visible: RgbColor,   // F - Not visible (black)
    pub g_sunset_early: RgbColor,  // G - Sunset before new moon (purple)
    pub h_no_rise_set: RgbColor,   // H - No sun/moon rise/set (black)
    pub i_moonset_early: RgbColor, // I - Moonset before sunset (red)
    pub j_combined: RgbColor,      // J - Combined G+I (dark purple)
    pub moon_line: RgbColor,       // Moon line (gray)
    pub altitude_line: RgbColor,   // Altitude line (yellow)
    pub diamond: RgbColor,         // Diamond marker (red) - for A/B earliest
    pub telescope: RgbColor,       // Circle marker (blue) - for C/D earliest
}

impl VisibilityColors {
    /// Create default visibility colors
    pub fn default() -> Self {
        Self {
            a_easily: RgbColor(62, 255, 0),          // Bright green
            b_perfect: RgbColor(109, 255, 62),       // Light green
            c_optical: RgbColor(158, 255, 0),        // Yellow-green
            d_optical_hard: RgbColor(250, 255, 0),   // Yellow
            e_not_telescope: RgbColor(255, 120, 60), // Orange
            f_not_visible: RgbColor(255, 255, 255),  // White
            g_sunset_early: RgbColor(106, 13, 173),  // Purple
            h_no_rise_set: RgbColor(255, 255, 255),  // White
            i_moonset_early: RgbColor(255, 0, 0),    // Red
            j_combined: RgbColor(181, 7, 87),        // Dark purple
            moon_line: RgbColor(0, 0, 0),            // Black
            altitude_line: RgbColor(139, 0, 0),      // Dark Red
            diamond: RgbColor(255, 0, 0),            // Red
            telescope: RgbColor(0, 0, 255),          // Blue
        }
    }

    /// Get color for visibility code
    pub fn get_color(&self, code: VisibilityCode) -> RgbColor {
        match code {
            VisibilityCode::A => self.a_easily,
            VisibilityCode::B => self.b_perfect,
            VisibilityCode::C => self.c_optical,
            VisibilityCode::D => self.d_optical_hard,
            VisibilityCode::E => self.e_not_telescope,
            VisibilityCode::F => self.f_not_visible,
            VisibilityCode::G => self.g_sunset_early,
            VisibilityCode::H => self.h_no_rise_set,
            VisibilityCode::I => self.i_moonset_early,
            VisibilityCode::J => self.j_combined,
        }
    }
}
