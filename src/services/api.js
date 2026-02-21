// API Service for communicating with Tauri Rust backend
// Handles all invoke calls to Rust functions

import { getEngineType } from "../components/EngineSelector.js";

// Helper to safely obtain Tauri invoke (works in tauri dev/build, guards plain vite)
let cachedInvoke = null;
let isTauriContext = false;

async function getInvoke() {
  if (cachedInvoke) return cachedInvoke;

  // Log current environment for debugging
  console.log("Detecting Tauri context...");
  console.log(
    "  window.__TAURI__ exists:",
    typeof window !== "undefined" && !!window.__TAURI__,
  );
  console.log("  window.__TAURI__.core:", window?.__TAURI__?.core);
  console.log("  window.__TAURI__.invoke:", window?.__TAURI__?.invoke);

  // Check if running in Tauri context
  if (typeof window !== "undefined" && window.__TAURI__) {
    // Tauri 2.x API structure
    if (window.__TAURI__.core?.invoke) {
      cachedInvoke = window.__TAURI__.core.invoke.bind(window.__TAURI__.core);
      isTauriContext = true;
      console.log("Tauri invoke loaded from window.__TAURI__.core");
      return cachedInvoke;
    }

    // Fallback for older Tauri API structure
    if (window.__TAURI__.invoke) {
      cachedInvoke = window.__TAURI__.invoke.bind(window.__TAURI__);
      isTauriContext = true;
      console.log("Tauri invoke loaded from window.__TAURI__");
      return cachedInvoke;
    }
  }

  // Try dynamic import as fallback
  try {
    const tauriApi = await import("@tauri-apps/api/core");
    // Only use Tauri invoke if we're actually in a Tauri context
    // (window.__TAURI__ exists AND we're not in a plain browser)
    if (tauriApi?.invoke && typeof window !== "undefined" && window.__TAURI__) {
      cachedInvoke = tauriApi.invoke;
      isTauriContext = true;
      console.log("Tauri invoke loaded via dynamic import");
      return cachedInvoke;
    }
  } catch (err) {
    console.warn("Tauri core import failed:", err.message);
  }

  // If still not available, fallback to HTTP (Sidecar Server)
  console.warn(
    "Tauri invoke not available. Falling back to HTTP (Sidecar Server)...",
  );
  isTauriContext = false;

  // Return a wrapper that mimics the invoke function but uses fetch
  cachedInvoke = async (command, args) => {
    // Map command names to API endpoints if necessary
    // For now, we assume endpoints match command names like /api/command_name
    let endpoint = `/api/${command}`;

    // Commands that have explicit routes in server.rs
    const explicitRoutes = [
      "calculate_hilal_visibility_command",
      "calculate_hilal_visibility_hijri_command",
      "validate_location_command",
      "gregorian_to_hijri_command",
      "hijri_to_gregorian_command",
      "get_prayer_times",
    ];

    // Special mapping for commands with shortened route names (optional, implemented 1:1 in server.rs for now)
    if (command === "calculate_hilal_visibility_command")
      endpoint = "/api/calculate_hilal";
    if (command === "calculate_hilal_visibility_hijri_command")
      endpoint = "/api/calculate_hilal_hijri";
    if (command === "validate_location_command")
      endpoint = "/api/validate_location";
    if (command === "gregorian_to_hijri_command")
      endpoint = "/api/gregorian_to_hijri";
    if (command === "hijri_to_gregorian_command")
      endpoint = "/api/hijri_to_gregorian";
    if (command === "get_prayer_times") endpoint = "/api/get_prayer_times";

    if (
      !explicitRoutes.includes(command) &&
      !endpoint.startsWith("/api/calculate_hilal")
    ) {
      console.warn(
        `Command '${command}' is not yet supported via HTTP sidecar.`,
      );
      throw new Error(`Command '${command}' not supported in browser mode.`);
    }

    // Convert array args to object with correct parameter names based on command
    let requestBody = {};

    // Handle both object and array arguments
    if (Array.isArray(args)) {
      // Array arguments: convert to object with named parameters
      if (command === "calculate_hilal_visibility_command") {
        requestBody = {
          location: args[0],
          year: args[1],
          month: args[2],
          day: args[3],
          engineType: args[4] || getEngineType(),
        };
      } else if (command === "calculate_hilal_visibility_hijri_command") {
        requestBody = {
          location: args[0],
          hijriYear: args[1],
          hijriMonth: args[2],
          hijriDay: args[3],
          engineType: args[4] || getEngineType(),
        };
      } else if (command === "validate_location_command") {
        requestBody = {
          location: args[0],
        };
      } else if (command === "gregorian_to_hijri_command") {
        requestBody = {
          year: args[0],
          month: args[1],
          day: args[2],
        };
      } else if (command === "hijri_to_gregorian_command") {
        requestBody = {
          year: args[0],
          month: args[1],
          day: args[2],
        };
      } else if (command === "get_prayer_times") {
        requestBody = {
          location: args[0],
          date: args[1],
        };
      } else {
        // For unsupported commands, pass args as-is
        requestBody = args;
      }
    } else {
      // Object arguments: use as-is
      requestBody = args;
    }

    // Determine host: use window.location.hostname to support access via IP
    const host = window.location.hostname;
    const port = 3000; // Sidecar server port
    const url = `http://${host}:${port}${endpoint}`;

    console.log(`📡 HTTP Fallback: POST ${url}`, requestBody);

    const response = await fetch(url, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify(requestBody),
    });

    if (!response.ok) {
      const errorText = await response.text();
      throw new Error(`HTTP Error ${response.status}: ${errorText}`);
    }

    return await response.json();
  };

  return cachedInvoke;
}

// Check if we're in Tauri context
export function isTauri() {
  return (
    isTauriContext || (typeof window !== "undefined" && !!window.__TAURI__)
  );
}

export class HilalAPI {
  constructor() {
    // Initialize any API-specific configuration here
  }

  /**
   * Calculate hilal visibility for all criteria
   * @param {Object} params - Calculation parameters
   * @param {Object} params.location - Location object {latitude, longitude, elevation, timezone}
   * @param {number} params.year - Gregorian year
   * @param {number} params.month - Gregorian month (1-12)
   * @param {number} params.day - Gregorian day (1-31)
   * @param {string} [params.engine_type="meeus"] - Engine calculation type
   * @returns {Promise<Object>} All criteria results with visibility
   */
  async calculateHilalAllCriteria(params) {
    try {
      console.log("API Call - calculateHilalAllCriteria:", params);
      const invoke = await getInvoke();
      const result = await invoke("calculate_hilal_visibility_command", {
        location: params.location,
        year: params.year,
        month: params.month,
        day: params.day,
        engineType: params.engine_type || params.engineType || getEngineType(),
      });

      console.log("API Response - calculateHilalAllCriteria:", result);
      return result;
    } catch (error) {
      console.error("API Error - calculateHilalAllCriteria:", error);
      throw new Error(
        `Failed to calculate hilal for all criteria: ${error.message}`,
      );
    }
  }

  /**
   * Get visibility zones for given criteria and date
   * @param {Object} params - Zone calculation parameters
   * @param {Date} params.date - Date for calculation
   * @param {string} params.criteria - Visibility criteria
   * @param {number} params.step_degrees - Grid resolution in degrees
   * @param {string} params.map_type - Map type: 'new' (New Crescent) or 'old' (Old Crescent)
   * @returns {Promise<Array>} Array of visibility zones
   */
  async getVisibilityZones(params) {
    try {
      console.log("API Call - getVisibilityZones:", params);
      console.log("🔍 DEBUG: Criteria being sent:", params.criteria);
      const invoke = await getInvoke();
      const result = await invoke("calculate_visibility_zones", {
        date: params.date.toISOString(),
        criteria: params.criteria,
        stepDegrees: params.step_degrees || 2.0,
        mapType: params.map_type || "new",
      });

      console.log(
        "API Response - getVisibilityZones: received",
        result ? result.length : 0,
        "zones",
      );
      // DEBUG: Log first zone to verify criteria used
      if (result && result.length > 0) {
        console.log(
          "🔍 DEBUG: First zone criteria:",
          result[0].criteria,
          "level:",
          result[0].visibility_level,
        );
      }
      return result;
    } catch (error) {
      console.error("API Error - getVisibilityZones:", error);
      throw new Error(`Failed to get visibility zones: ${error.message}`);
    }
  }

  /**
   * Get ephemeris data for astronomical calculations
   * @param {Object} params - Ephemeris parameters
   * @param {Object} params.location - Location object
   * @param {Date} params.start_date - Start date
   * @param {Date} params.end_date - End date
   * @returns {Promise<Array>} Ephemeris data
   */
  async getEphemeris(params) {
    try {
      console.log("API Call - getEphemeris:", params);
      const invoke = await getInvoke();
      const result = await invoke("get_ephemeris_data", {
        location: params.location,
        start_date: params.start_date.toISOString(),
        end_date: params.end_date.toISOString(),
      });

      console.log("API Response - getEphemeris:", result);
      return result;
    } catch (error) {
      console.error("API Error - getEphemeris:", error);
      throw new Error(`Failed to get ephemeris data: ${error.message}`);
    }
  }

  /**
   * Calculate Qibla direction
   * @param {Object} params - Qibla calculation parameters
   * @param {Object} params.location - Location object
   * @returns {Promise<Object>} Qibla direction data
   */
  async calculateQibla(params) {
    try {
      console.log("API Call - calculateQibla:", params);
      const invoke = await getInvoke();
      const result = await invoke("calculate_qibla_direction", {
        location: params.location,
      });

      console.log("API Response - calculateQibla:", result);
      return result;
    } catch (error) {
      console.error("API Error - calculateQibla:", error);
      throw new Error(`Failed to calculate Qibla: ${error.message}`);
    }
  }

  /**
   * Get prayer times
   * @param {Object} params - Prayer times parameters
   * @param {Object} params.location - Location object
   * @param {Date} params.date - Date for calculation
   * @returns {Promise<Object>} Prayer times data
   */
  async getPrayerTimes(params) {
    try {
      console.log("API Call - getPrayerTimes:", params);
      const invoke = await getInvoke();
      const result = await invoke("get_prayer_times", {
        location: params.location,
        date: params.date.toISOString(),
      });

      console.log("API Response - getPrayerTimes:", result);
      return result;
    } catch (error) {
      console.error("API Error - getPrayerTimes:", error);
      throw new Error(`Failed to get prayer times: ${error.message}`);
    }
  }

  /**
   * Get detailed hilal data for specific location and date
   * @param {Object} params - Parameters
   * @param {Object} params.location - Location object
   * @param {number} params.year - Year
   * @param {number} params.month - Month
   * @param {number} params.day - Day
   * @returns {Promise<Object>} Detailed hilal data
   */
  async getDetailedHilalData(params) {
    try {
      console.log("API Call - getDetailedHilalData:", params);
      const invoke = await getInvoke();
      const result = await invoke("get_detailed_hilal_data", {
        location: params.location,
        year: params.year,
        month: params.month,
        day: params.day,
      });

      console.log("API Response - getDetailedHilalData:", result);
      return result;
    } catch (error) {
      console.error("API Error - getDetailedHilalData:", error);
      throw new Error(`Failed to get detailed hilal data: ${error.message}`);
    }
  }

  /**
   * Get astronomical data for specific location and time
   * @param {Object} params - Astronomical data parameters
   * @param {Object} params.location - Location object {latitude, longitude, elevation, timezone}
   * @param {number} params.year - Gregorian year
   * @param {number} params.month - Gregorian month (1-12)
   * @param {number} params.day - Gregorian day (1-31)
   * @param {number} params.hour - Hour (0-23)
   * @param {number} params.minute - Minute (0-59)
   * @param {string} [params.engine_type="meeus"] - Engine calculation type
   * @returns {Promise<Object>} Astronomical data with sun/moon positions
   */
  async getAstronomicalDataNew(params) {
    try {
      console.log("API Call - getAstronomicalDataNew:", params);
      const invoke = await getInvoke();
      const result = await invoke("get_astronomical_data_command", {
        location: params.location,
        year: params.year,
        month: params.month,
        day: params.day,
        hour: params.hour || 12,
        minute: params.minute || 0,
        engineType: params.engine_type || params.engineType || getEngineType(),
      });

      console.log("API Response - getAstronomicalDataNew:", result);
      return result;
    } catch (error) {
      console.error("API Error - getAstronomicalDataNew:", error);
      throw new Error(`Failed to get astronomical data: ${error.message}`);
    }
  }

  /**
   * Validate location coordinates
   * @param {Object} location - Location to validate
   * @returns {Promise<Object>} Validation result with error list
   */
  async validateLocation(location) {
    try {
      console.log("API Call - validateLocation:", location);
      const invoke = await getInvoke();
      const result = await invoke("validate_location_command", { location });

      console.log("API Response - validateLocation:", result);
      return result;
    } catch (error) {
      console.error("API Error - validateLocation:", error);
      throw new Error(`Failed to validate location: ${error.message}`);
    }
  }

  /**
   * Convert Gregorian date to Hijri
   * @param {number} year - Gregorian year
   * @param {number} month - Gregorian month (1-12)
   * @param {number} day - Gregorian day (1-31)
   * @returns {Promise<Object>} Hijri date {year, month, day}
   */
  async gregorianToHijriOld(year, month, day) {
    try {
      console.log("API Call - gregorianToHijriOld:", { year, month, day });
      const invoke = await getInvoke();
      const result = await invoke("gregorian_to_hijri_command", {
        year,
        month,
        day,
      });

      console.log("API Response - gregorianToHijriOld:", result);
      return result;
    } catch (error) {
      console.error("API Error - gregorianToHijriOld:", error);
      throw new Error(`Failed to convert to Hijri: ${error.message}`);
    }
  }

  /**
   * Convert Hijri date to Gregorian
   * @param {number} year - Hijri year
   * @param {number} month - Hijri month (1-12)
   * @param {number} day - Hijri day (1-30)
   * @returns {Promise<Object>} Gregorian date {year, month, day}
   */
  async hijriToGregorianOld(year, month, day) {
    try {
      console.log("API Call - hijriToGregorianOld:", { year, month, day });
      const invoke = await getInvoke();
      const result = await invoke("hijri_to_gregorian_command", {
        year,
        month,
        day,
      });

      console.log("API Response - hijriToGregorianOld:", result);
      return result;
    } catch (error) {
      console.error("API Error - hijriToGregorianOld:", error);
      throw new Error(`Failed to convert to Gregorian: ${error.message}`);
    }
  }

  /**
   * Run astronomical validation tests
   * @returns {Promise<Object>} Validation results {success, message, details}
   */
  async runValidationTests() {
    try {
      console.log("API Call - runValidationTests");
      const invoke = await getInvoke();
      const result = await invoke("run_validation_tests_command");

      console.log("API Response - runValidationTests:", result);
      return result;
    } catch (error) {
      console.error("API Error - runValidationTests:", error);
      throw new Error(`Failed to run validation tests: ${error.message}`);
    }
  }

  /**
   * Get prayer times using Hijri date input
   * @param {Object} params - Prayer times parameters
   * @param {Object} params.location - Location object
   * @param {number} params.hijriYear - Hijri year
   * @param {number} params.hijriMonth - Hijri month (1-12)
   * @param {number} params.hijriDay - Hijri day (1-30)
   * @returns {Promise<Object>} Prayer times data
   */
  async getPrayerTimesHijri(params) {
    try {
      console.log("API Call - getPrayerTimesHijri:", params);
      const invoke = await getInvoke();
      const result = await invoke("get_prayer_times_hijri", {
        location: params.location,
        hijri_year: params.hijri_year,
        hijri_month: params.hijri_month,
        hijri_day: params.hijri_day,
      });

      console.log("API Response - getPrayerTimesHijri:", result);
      return result;
    } catch (error) {
      console.error("API Error - getPrayerTimesHijri:", error);
      throw new Error(
        `Failed to get prayer times for Hijri date: ${error.message}`,
      );
    }
  }

  /**
   * Get visibility zones using Hijri date input
   * @param {Object} params - Zone calculation parameters
   * @param {number} params.hijriYear - Hijri year
   * @param {number} params.hijriMonth - Hijri month (1-12)
   * @param {number} params.hijriDay - Hijri day (1-30)
   * @param {string} params.criteria - Visibility criteria
   * @param {number} params.step_degrees - Grid resolution in degrees
   * @param {string} params.map_type - Map type: 'new' (New Crescent) or 'old' (Old Crescent)
   * @returns {Promise<Array>} Array of visibility zones
   */
  async getVisibilityZonesHijri(params) {
    try {
      console.log("API Call - getVisibilityZonesHijri:", params);
      const invoke = await getInvoke();
      const result = await invoke("calculate_visibility_zones_hijri", {
        hijri_year: params.hijri_year,
        hijri_month: params.hijri_month,
        hijri_day: params.hijri_day,
        criteria: params.criteria,
        step_degrees: params.step_degrees || 2.0,
        mapType: params.map_type || "new",
      });

      console.log("API Response - getVisibilityZonesHijri:", result);
      return result;
    } catch (error) {
      console.error("API Error - getVisibilityZonesHijri:", error);
      throw new Error(
        `Failed to get visibility zones for Hijri date: ${error.message}`,
      );
    }
  }

  /**
   * Get detailed hilal data using Hijri date input
   * @param {Object} params - Parameters
   * @param {Object} params.location - Location object
   * @param {number} params.hijriYear - Hijri year
   * @param {number} params.hijriMonth - Hijri month (1-12)
   * @param {number} params.hijriDay - Hijri day (1-30)
   * @returns {Promise<Object>} Detailed hilal data
   */
  async getDetailedHilalDataHijri(params) {
    try {
      console.log("API Call - getDetailedHilalDataHijri:", params);
      const invoke = await getInvoke();
      const result = await invoke("get_detailed_hilal_data_hijri", {
        location: params.location,
        hijri_year: params.hijri_year,
        hijri_month: params.hijri_month,
        hijri_day: params.hijri_day,
      });

      console.log("API Response - getDetailedHilalDataHijri:", result);
      return result;
    } catch (error) {
      console.error("API Error - getDetailedHilalDataHijri:", error);
      throw new Error(
        `Failed to get detailed hilal data for Hijri date: ${error.message}`,
      );
    }
  }

  /**
   * Calculate hilal visibility for all criteria using Hijri date input
   * @param {Object} params - Calculation parameters
   * @param {Object} params.location - Location object {latitude, longitude, elevation, timezone}
   * @param {number} params.hijriYear - Hijri year
   * @param {number} params.hijriMonth - Hijri month (1-12)
   * @param {number} params.hijriDay - Hijri day (1-30)
   * @param {string} [params.engine_type="meeus"] - Engine calculation type
   * @returns {Promise<Object>} All criteria results with visibility
   */
  async calculateHilalAllCriteriaHijri(params) {
    try {
      console.log("API Call - calculateHilalAllCriteriaHijri:", params);
      const invoke = await getInvoke();
      const result = await invoke("calculate_hilal_visibility_hijri_command", {
        location: params.location,
        hijriYear: params.hijri_year || params.hijriYear,
        hijriMonth: params.hijri_month || params.hijriMonth,
        hijriDay: params.hijri_day || params.hijriDay,
        engineType: params.engine_type || params.engineType || getEngineType(),
      });

      console.log("API Response - calculateHilalAllCriteriaHijri:", result);
      return result;
    } catch (error) {
      console.error("API Error - calculateHilalAllCriteriaHijri:", error);
      throw new Error(
        `Failed to calculate hilal for Hijri date: ${error.message}`,
      );
    }
  }

  /**
   * Convert Gregorian date to Hijri date
   * @param {Object} params - Parameters
   * @param {number} params.year - Gregorian year
   * @param {number} params.month - Gregorian month (1-12)
   * @param {number} params.day - Gregorian day (1-31)
   * @returns {Promise<Object>} Hijri date { year, month, day }
   */
  async gregorianToHijri(params) {
    try {
      console.log("API Call - gregorianToHijri:", params);
      const invoke = await getInvoke();
      const result = await invoke("gregorian_to_hijri_command", {
        year: params.year,
        month: params.month,
        day: params.day,
      });
      console.log("API Response - gregorianToHijri:", result);
      return result;
    } catch (error) {
      console.error("API Error - gregorianToHijri:", error);
      throw new Error(`Failed to convert Gregorian to Hijri: ${error.message}`);
    }
  }

  /**
   * Convert Hijri date to Gregorian date
   * @param {Object} params - Parameters
   * @param {number} params.year - Hijri year
   * @param {number} params.month - Hijri month (1-12)
   * @param {number} params.day - Hijri day (1-30)
   * @returns {Promise<Object>} Gregorian date { year, month, day }
   */
  async hijriToGregorian(params) {
    try {
      console.log("API Call - hijriToGregorian:", params);
      const invoke = await getInvoke();
      const result = await invoke("hijri_to_gregorian_command", {
        year: params.year,
        month: params.month,
        day: params.day,
      });
      console.log("API Response - hijriToGregorian:", result);
      return result;
    } catch (error) {
      console.error("API Error - hijriToGregorian:", error);
      throw new Error(`Failed to convert Hijri to Gregorian: ${error.message}`);
    }
  }

  /**
   * Generate map visibility image
   * @param {Object} params - Parameters
   * @returns {Promise<Object>} Map image data
   */
  async generateMapImage(params) {
    try {
      console.log("API Call - generateMapImage:", params);
      const invoke = await getInvoke();
      const result = await invoke("generate_map_image", {
        year: params.year,
        month: params.month,
        day: params.day,
        criteria: params.criteria,
        mapType: params.mapType,
        isEvening: params.isEvening,
      });
      return result;
    } catch (error) {
      console.error("API Error - generateMapImage:", error);
      const message =
        error.message ||
        (typeof error === "string" ? error : JSON.stringify(error));
      throw new Error(`Failed to generate map image: ${message}`);
    }
  }

  /**
   * Jalankan verifikasi Odeh & Yallop untuk 12 lokasi uji global
   * Membandingkan Metode Peta (Best Time) vs Metode Menu (Sunset/Best Time)
   * @param {Object} params - Parameters
   * @param {number} params.year - Tahun
   * @param {number} params.month - Bulan (1-12)
   * @param {number} params.day - Hari (1-31)
   * @param {boolean} params.isEvening - Apakah perhitungan sore (true) atau pagi (false)
   * @returns {Promise<Object>} Hasil verifikasi dengan perbandingan semua lokasi
   */
  async runOdehYallopVerification(params) {
    try {
      console.log("API Call - runOdehYallopVerification:", params);
      const invoke = await getInvoke();
      const result = await invoke("run_odeh_yallop_verification", {
        year: params.year,
        month: params.month,
        day: params.day,
        isEvening: params.isEvening !== undefined ? params.isEvening : true,
      });
      console.log("API Response - runOdehYallopVerification:", result);
      return result;
    } catch (error) {
      console.error("API Error - runOdehYallopVerification:", error);
      const message =
        error.message ||
        (typeof error === "string" ? error : JSON.stringify(error));
      throw new Error(`Gagal menjalankan verifikasi Odeh & Yallop: ${message}`);
    }
  }

  /**
   * Calculate criteria at specific location using map method (best time)
   * This extracts criteria data from map calculation for a specific coordinate
   * @param {Object} params - Parameters
   * @param {number} params.latitude - Latitude
   * @param {number} params.longitude - Longitude
   * @param {number} params.elevation - Elevation in meters
   * @param {number} params.timezone - Timezone offset
   * @param {number} params.year - Year
   * @param {number} params.month - Month (1-12)
   * @param {number} params.day - Day (1-31)
   * @param {string} params.criteria - Criteria: "odeh" or "yallop"
   * @param {boolean} params.isEvening - Is evening calculation
   * @returns {Promise<Object>} Criteria result {visibility_code, visibility_description, sunset_jd, moon_altitude_at_sunset, calculation_type}
   */
  async calculateCriteriaAtLocation(params) {
    try {
      console.log("API Call - calculateCriteriaAtLocation:", params);
      const invoke = await getInvoke();
      const result = await invoke("calculate_criteria_at_location", {
        latitude: params.latitude,
        longitude: params.longitude,
        elevation: params.elevation,
        timezone: params.timezone,
        year: params.year,
        month: params.month,
        day: params.day,
        criteria: params.criteria,
        isEvening: params.isEvening,
      });
      console.log("API Response - calculateCriteriaAtLocation:", result);
      return result;
    } catch (error) {
      console.error("API Error - calculateCriteriaAtLocation:", error);
      const message =
        error.message ||
        (typeof error === "string" ? error : JSON.stringify(error));
      throw new Error(`Failed to calculate criteria at location: ${message}`);
    }
  }
}
