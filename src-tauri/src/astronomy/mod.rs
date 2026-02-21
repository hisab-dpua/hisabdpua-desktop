//! Module untuk perhitungan astronomi dasar
//!
//! Sejak v2.1.2, module ini juga mengekspor abstraksi `AstroProvider` trait
//! yang memungkinkan pergantian mesin kalkulasi (Meeus / Astronomy-Engine).

// ─── Phase 1: AstroProvider Trait Abstraction ──────────────────────────────
pub mod astro_provider;
pub mod engine_provider;
pub mod meeus_provider;

// ─── Delta T Models (Phase 4.2) ────────────────────────────────────────────────
pub mod delta_t;

// ─── Core Astronomy Modules ────────────────────────────────────────────────
pub mod arcv;
pub mod conjunction;
pub mod coordinates;
pub mod ephemeris_utils;
pub mod hilal;
pub mod lunar_position;
pub mod moon;
pub mod moon_phases;
pub mod moon_phases_vb6;
pub mod moon_phases_vb6_debug; // VB6-style moon phases calculation
pub mod moonrise_moonset; // NEW: Corrected moonset calculation
pub mod nutation;
pub mod observer;
pub mod parallax;
pub mod prayer;
pub mod schaefer_model; // NEW: Schaefer's Dynamic Visibility Model
pub mod sun;
pub mod sun_meeus;
pub mod sun_vb6;
pub mod topocentric;
pub mod visibility;

// Re-export untuk kemudahan akses
pub use moon::{age_since_new_moon, phase};
pub use moon_phases::calculate_new_moon_jde;
pub use sun::{calculate_sunrise, calculate_sunset, declination, equation_of_time};

// Re-export posisi dengan nama spesifik untuk menghindari konflik
pub use moon::geocentric_position as moon_position;
pub use sun::geocentric_position as sun_position;

// Re-export hilal functions
pub use hilal::{
    altitude_at_sunset, crescent_width_at_sunset, elongation_at_sunset, horizontal_moon_parallax,
    illumination_at_sunset, moon_age_at_sunset,
};

// Re-export parallax functions
pub use parallax::{moon_topocentric_correction, parallax_correction_azimuth};

// Re-export ARCV functions
pub use arcv::{calculate_arcv, calculate_arcv_yallop};

// Re-export conjunction functions
pub use conjunction::{
    find_conjunction, find_conjunction_after, find_conjunction_before, find_conjunction_for_month,
    find_conjunction_with_config, Conjunction, ConjunctionInfo, RefinementConfig,
};

// Re-export ephemeris_utils functions for debugging
pub use ephemeris_utils::{
    calculate_arah_hilal, calculate_crescent_direction, calculate_crescent_width,
    calculate_delta_t, calculate_illumination, calculate_kedudukan_hilal, calculate_lag_time,
    calculate_moonrise, calculate_moonset, calculate_phase_angle_geocentric, format_jd_to_datetime,
    geo2topo_declination, geo2topo_ra, get_moon_position_data, modulus, modulus_vb6,
    refraction_apparent_altitude, ymd_to_jd, MoonPosData,
};
pub use moonrise_moonset::calculate_moonset_corrected;
pub use observer::AstroObserver;

// Re-export Schaefer visibility model
pub use schaefer_model::{
    quick_visibility_check, ExperienceLevel, ObserverConfig, SchaeferModel, VisibilityResult,
    WeatherData,
};

// Re-export Phase 1: AstroProvider trait system
pub use astro_provider::{
    create_provider, AstroError, AstroProvider, EngineType, ProviderPosition,
};

// Re-export Delta T models (Phase 4.2)
pub use delta_t::{calculate_delta_t as calculate_delta_t_model, delta_t_from_jd, DeltaTModel};
