use crate::GeoLocation;

/// AstroObserver wrapper for geographic location
/// Matches reference project structure for architectural parity
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AstroObserver {
    pub latitude: f64,  // degrees
    pub longitude: f64, // degrees
    pub height: f64,    // meters (maps from GeoLocation.elevation)
}

impl AstroObserver {
    /// Create a new observer from latitude, longitude, and height
    pub fn new(latitude: f64, longitude: f64, height: f64) -> Self {
        Self {
            latitude,
            longitude,
            height,
        }
    }
}

/// Compatibility conversion from GeoLocation
impl From<&GeoLocation> for AstroObserver {
    fn from(loc: &GeoLocation) -> Self {
        Self {
            latitude: loc.latitude,
            longitude: loc.longitude,
            height: loc.elevation,
        }
    }
}

impl From<GeoLocation> for AstroObserver {
    fn from(loc: GeoLocation) -> Self {
        Self::from(&loc)
    }
}
