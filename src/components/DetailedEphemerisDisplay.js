// Detailed Ephemeris Display Component - VB6-like Output
// Shows complete astronomical data matching VB6 calculation output

import { i18n } from "../services/i18n.js";

export class DetailedEphemerisDisplay extends HTMLElement {
  constructor() {
    super();
    this.ephemerisData = null;
    this.locationData = null;
    this.observationDate = null;
    this.i18n = i18n;
  }

  connectedCallback() {
    try {
      this.render();
      this.setupLanguageChangeListener();
    } catch (error) {
      console.error("❌ Error rendering DetailedEphemerisDisplay:", error);
      this.innerHTML = `
        <div class="ephemeris-display">
          <div class="error-state">
            <p><svg class="w-5 h-5 text-warning inline mr-1" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/></svg> Failed to load component</p>
            <p>${error.message}</p>
          </div>
        </div>
      `;
    }
  }

  setupLanguageChangeListener() {
    window.addEventListener("language-changed", () => {
      console.log(
        "🔄 DetailedEphemerisDisplay: Language changed, re-rendering",
      );
      if (this.ephemerisData) {
        this.renderEphemerisTableAndUpdateDOM();
      } else {
        // Re-render the entire component including header and buttons
        this.render();
      }
    });
  }

  renderEphemerisTableAndUpdateDOM() {
    const content = this.querySelector("#ephemeris-content");
    if (content) {
      content.innerHTML = this.renderEphemerisTable();
    }
    // Also update the header and buttons text
    this.updateStaticText();
  }

  updateStaticText() {
    // Update header title
    const header = this.querySelector("h3");
    if (header) {
      header.innerHTML = `
        <svg class="w-6 h-6 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="20" x2="18" y2="10"/><line x1="12" y1="20" x2="12" y2="4"/><line x1="6" y1="20" x2="6" y2="14"/></svg>
        ${this.t("tabLabels.ephemeris", "Detailed Ephemeris Data")}
      `;
    }
    // Update buttons
    const exportTxtBtn = this.querySelector("#export-ephemeris-txt");
    const exportCsvBtn = this.querySelector("#export-ephemeris-csv");
    const printBtn = this.querySelector("#print-ephemeris");

    if (exportTxtBtn) {
      exportTxtBtn.innerHTML = `
        <svg class="w-4 h-4" viewBox="0 0 24 24" fill="currentColor"><path d="M14 2H6c-1.1 0-1.99.9-1.99 2L4 20c0 1.1.89 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm2 16H8v-2h8v2zm0-4H8v-2h8v2zm-3-5V3.5L18.5 9H13z"/></svg>
        ${this.t("export.saveTXT", "Save TXT")}
      `;
    }
    if (exportCsvBtn) {
      exportCsvBtn.innerHTML = `
        <svg class="w-4 h-4" viewBox="0 0 24 24" fill="currentColor"><path d="M14 2H6c-1.1 0-1.99.9-1.99 2L4 20c0 1.1.89 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm2 16H8v-2h8v2zm0-4H8v-2h8v2zm-3-5V3.5L18.5 9H13z"/></svg>
        ${this.t("export.saveCSV", "Save CSV")}
      `;
    }
  }

  t(key, defaultValue = key) {
    if (this.i18n && this.i18n.t) {
      return this.i18n.t(key, defaultValue);
    }
    return defaultValue;
  }

  formatRA(degrees) {
    const isNegative = degrees < 0;
    const absDegrees = (Math.abs(degrees) + 360) % 360;
    const hours = absDegrees / 15;
    const h = Math.floor(hours);
    const minDecimal = (hours - h) * 60;
    const m = Math.floor(minDecimal);
    const s = ((minDecimal - m) * 60).toFixed(2);

    const sign = isNegative ? "-" : "";
    return `${sign}${h}h ${m.toString().padStart(2, "0")}m ${s.toString().padStart(2, "0")}s`;
  }

  render() {
    this.innerHTML = `
      <div class="ephemeris-display">
        <h3 class="flex items-center gap-2">
          <svg class="w-6 h-6 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="20" x2="18" y2="10"/><line x1="12" y1="20" x2="12" y2="4"/><line x1="6" y1="20" x2="6" y2="14"/></svg>
          ${this.t("ephemeris.title", "Detailed Ephemeris Data")}
        </h3>
        
        <div id="ephemeris-content" class="ephemeris-content">
          <div class="no-data">
            <p><svg class="w-5 h-5 inline mr-1 opacity-60" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="2" width="16" height="20" rx="2" ry="2"/><line x1="8" y1="6" x2="16" y2="6"/><line x1="8" y1="10" x2="16" y2="10"/><line x1="8" y1="14" x2="16" y2="14"/><line x1="8" y1="18" x2="16" y2="18"/></svg> ${this.t("messages.noData", "Perform a calculation to see detailed ephemeris data")}</p>
          </div>
        </div>

        <div class="flex flex-wrap gap-2 mt-4 pt-4 border-t border-base-300">
          <button id="export-ephemeris-txt" class="btn btn-outline btn-sm btn-info gap-2">
            <svg class="w-4 h-4" viewBox="0 0 24 24" fill="currentColor"><path d="M14 2H6c-1.1 0-1.99.9-1.99 2L4 20c0 1.1.89 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm2 16H8v-2h8v2zm0-4H8v-2h8v2zm-3-5V3.5L18.5 9H13z"/></svg>
            ${this.t("export.saveTXT", "Save TXT")}
          </button>
          <button id="export-ephemeris-csv" class="btn btn-outline btn-sm btn-success gap-2">
            <svg class="w-4 h-4" viewBox="0 0 24 24" fill="currentColor"><path d="M14 2H6c-1.1 0-1.99.9-1.99 2L4 20c0 1.1.89 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm2 16H8v-2h8v2zm0-4H8v-2h8v2zm-3-5V3.5L18.5 9H13z"/></svg>
            ${this.t("export.saveCSV", "Save CSV")}
          </button>
          <button id="print-ephemeris" class="btn btn-outline btn-sm btn-ghost gap-2">
            <svg class="w-4 h-4" viewBox="0 0 24 24" fill="currentColor"><path d="M19 8H5c-1.66 0-3 1.34-3 3v6h4v4h12v-4h4v-6c0-1.66-1.34-3-3-3zm-3 11H8v-5h8v5zm3-7c-.55 0-1-.45-1-1s.45-1 1-1 1 .45 1 1-.45 1-1 1zm-1-9H6v4h12V3z"/></svg>
            ${this.t("buttons.print", "Print")}
          </button>
        </div>
      </div>
    `;

    this.setupEventListeners();
  }

  setupEventListeners() {
    const exportTxtBtn = this.querySelector("#export-ephemeris-txt");
    const exportCsvBtn = this.querySelector("#export-ephemeris-csv");
    const printBtn = this.querySelector("#print-ephemeris");

    if (exportTxtBtn) {
      exportTxtBtn.addEventListener("click", () => this.exportToTXT());
    }

    if (exportCsvBtn) {
      exportCsvBtn.addEventListener("click", () => this.exportToCSV());
    }

    if (printBtn) {
      printBtn.addEventListener("click", () => this.printEphemeris());
    }
  }

  updateData(result) {
    try {
      // Validate input
      if (!result) {
        console.warn("⚠️ No result provided to DetailedEphemerisDisplay");
        this.renderNoData();
        return;
      }

      this.ephemerisData = result.ephemeris;
      this.locationData = result.location;
      this.observationDate = result.observation_date;
      this.conjunctionInfo = result.conjunction_info;

      const content = this.querySelector("#ephemeris-content");

      if (!content) {
        console.error("❌ Ephemeris content element not found");
        return;
      }

      if (!this.ephemerisData) {
        content.innerHTML = `
          <div class="no-data">
            <p><svg class="w-5 h-5 text-error inline mr-1" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="15" y1="9" x2="9" y2="15"/><line x1="9" y1="9" x2="15" y2="15"/></svg> ${this.t("messages.noData", "No ephemeris data available")}</p>
          </div>
        `;
        return;
      }

      content.innerHTML = this.renderEphemerisTable();
    } catch (error) {
      console.error("❌ Error updating ephemeris data:", error);
      const content = this.querySelector("#ephemeris-content");
      if (content) {
        content.innerHTML = `
          <div class="error-state">
            <p><svg class="w-5 h-5 text-error inline mr-1" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="15" y1="9" x2="9" y2="15"/><line x1="9" y1="9" x2="15" y2="15"/></svg> ${this.t("messages.error", "Error displaying ephemeris data")}</p>
            <p>${error.message}</p>
          </div>
        `;
      }
    }
  }

  renderNoData() {
    const content = this.querySelector("#ephemeris-content");
    if (content) {
      content.innerHTML = `
        <div class="no-data">
          <p><svg class="w-5 h-5 inline mr-1 opacity-60" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="2" width="16" height="20" rx="2" ry="2"/><line x1="8" y1="6" x2="16" y2="6"/><line x1="8" y1="10" x2="16" y2="10"/><line x1="8" y1="14" x2="16" y2="14"/><line x1="8" y1="18" x2="16" y2="18"/></svg> ${this.t("messages.noData", "Perform a calculation to see detailed ephemeris data")}</p>
        </div>
      `;
    }
  }

  renderEphemerisTable() {
    return `
      <div class="space-y-8">
        <div class="card bg-base-200 shadow-inner">
          <div class="card-body p-4">
            <h4 class="text-xl font-bold flex items-center gap-2">
              <svg class="w-5 h-5 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z"/></svg>
              ${this.t("app.title", "HISAB HILAL")} - ${this.formatDate()}
            </h4>
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4 mt-2 opacity-80 text-sm">
              <p class="flex items-center gap-1">
                <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 10c0 7-9 13-9 13s-9-6-9-13a9 9 0 0 1 18 0z"/><circle cx="12" cy="10" r="3"/></svg>
                <strong>${this.t("labels.location", "Location")}:</strong> ${this.formatLocation()}
              </p>
              <p class="flex items-center gap-1">
                <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>
                <strong>${this.t("labels.coordinates", "Coordinates")}:</strong> ${this.formatCoordinates()}
              </p>
            </div>
          </div>
        </div>

        <div class="grid grid-cols-1 xl:grid-cols-2 gap-6">
          ${this.renderTimeSection()}
          ${this.renderDistanceSection()}
          ${this.renderEclipticSection()}
          ${this.renderEquatorialSection()}
          ${this.renderHorizontalSection()}
          ${this.renderCorrectionsSection()}
        </div>
        
        <div class="mt-8">
          ${this.renderHilalDataSection()}
        </div>
      </div>
    `;
  }

  renderTimeSection() {
    const eph = this.ephemerisData;
    const s = this.t("labels.secondsShort", "s");

    // Get conjunction info from parent result if available
    const conjInfo = this.conjunctionInfo;

    // Get location timezone for local time conversion
    const locationTimezone = this.locationData?.timezone ?? 0;

    // Helper to format date as "17 Februari 2026"
    const formatDateIndonesian = (date) => {
      const months = [
        "Januari",
        "Februari",
        "Maret",
        "April",
        "Mei",
        "Juni",
        "Juli",
        "Agustus",
        "September",
        "Oktober",
        "November",
        "Desember",
      ];
      const day = date.getDate();
      const month = months[date.getMonth()];
      const year = date.getFullYear();
      return `${day} ${month} ${year}`;
    };

    // Helper to format time as "19:01:02"
    const formatTime = (date) => {
      const h = date.getHours().toString().padStart(2, "0");
      const m = date.getMinutes().toString().padStart(2, "0");
      const s = date.getSeconds().toString().padStart(2, "0");
      return `${h}:${m}:${s}`;
    };

    // Format JD to Local Time string (using location timezone) - format: "17 Februari 2026 19:01:02"
    const formatJDLocal = (jd) => {
      if (!jd || !isFinite(jd)) return "N/A";
      // JD is in UTC, add timezone to get local time
      const jdLocal = jd + locationTimezone / 24.0;
      const jd0 = 2451545.0;
      const daysSinceJ2000 = jdLocal - jd0;
      const date = new Date(2000, 0, 1, 12, 0, 0);
      date.setTime(date.getTime() + daysSinceJ2000 * 24 * 60 * 60 * 1000);
      return `${formatDateIndonesian(date)} ${formatTime(date)}`;
    };

    // Format JD to GMT/UTC string - format: "17 Februari 2026 12:01:02"
    const formatJDGmt = (jd) => {
      if (!jd || !isFinite(jd)) return "N/A";
      const jd0 = 2451545.0;
      const daysSinceJ2000 = jd - jd0;
      const date = new Date(2000, 0, 1, 12, 0, 0);
      date.setTime(date.getTime() + daysSinceJ2000 * 24 * 60 * 60 * 1000);
      return `${formatDateIndonesian(date)} ${formatTime(date)}`;
    };

    // Format timezone offset - format: "UTC+07:00"
    const formatTimezone = (tz) => {
      if (tz === undefined || tz === null) return "";
      const sign = tz >= 0 ? "+" : "-";
      const absTz = Math.abs(tz);
      const hours = Math.floor(absTz);
      const minutes = Math.abs((absTz - hours) * 60);
      if (minutes > 0) {
        return `UTC${sign}${hours.toString().padStart(2, "0")}:${minutes.toString().padStart(2, "0")}`;
      }
      return `UTC${sign}${hours.toString().padStart(2, "0")}`;
    };

    // Format time difference
    const formatDiff = (hours) => {
      if (hours === undefined || hours === null) return "N/A";
      const sign = hours >= 0 ? "+" : "-";
      const absHours = Math.abs(hours);
      const h = Math.floor(absHours);
      const m = Math.floor((absHours - h) * 60);
      const s = Math.floor(((absHours - h) * 60 - m) * 60);
      return `${sign}${h}h ${m.toString().padStart(2, "0")}m ${s.toString().padStart(2, "0")}s`;
    };

    const tzStr = formatTimezone(locationTimezone);

    if (conjInfo) {
      // New layout: Separate rows for Geocentric and Topocentric, each with Local Time and GMT
      return `
        <div class="card bg-base-100 border border-base-300">
          <div class="card-body p-0">
            <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
              <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>
              <span>${this.t("ephemeris.timeInfo", "Time Information")}</span>
            </div>
            <div class="overflow-x-auto">
              <table class="table table-zebra table-sm w-full">
                <thead>
                  <tr>
                    <th>${this.t("ephemeris.parameter", "Parameter")}</th>
                    <th class="text-right">${this.t("ephemeris.localTime", "Local Time")}</th>
                    <th class="text-right">${this.t("ephemeris.gmt", "GMT/UTC")}</th>
                  </tr>
                </thead>
                <tbody>
                  <tr class="bg-primary/5">
                    <td class="font-bold">${this.t("results.conjunctionGeo", "Conjunction (Ijtima') Geocentric")}</td>
                    <td class="text-right font-mono">${formatJDLocal(conjInfo.geocentric.jd_utc)} ${tzStr}</td>
                    <td class="text-right font-mono text-secondary">${formatJDGmt(conjInfo.geocentric.jd_utc)} GMT</td>
                  </tr>
                  <tr class="bg-primary/5">
                    <td class="font-bold">${this.t("results.conjunctionTopo", "Conjunction (Ijtima') Topocentric")}</td>
                    <td class="text-right font-mono">${formatJDLocal(conjInfo.topocentric.jd_utc)} ${tzStr}</td>
                    <td class="text-right font-mono text-secondary">${formatJDGmt(conjInfo.topocentric.jd_utc)} GMT</td>
                  </tr>
                  <tr>
                    <td class="font-medium">${this.t("results.timeDifference", "Time Difference (Topo - Geo)")}</td>
                    <td class="text-right font-mono text-accent font-bold" colspan="2">${formatDiff(conjInfo.time_difference_hours)}</td>
                  </tr>
                  <tr><td>${this.t("results.sunsetTime", "Sunset Time")}</td><td class="text-right font-mono text-primary font-bold" colspan="2">${eph?.sunset_time ?? "N/A"}</td></tr>
                  <tr><td>${this.t("results.moonsetTime", "Moonset Time")}</td><td class="text-right font-mono" colspan="2">${eph?.moonset_time ?? "N/A"}</td></tr>
                  <tr><td>${this.t("results.lagTime", "Lag Time")}</td><td class="text-right font-mono font-bold text-secondary" colspan="2">${eph?.lag_time ?? "N/A"}</td></tr>
                  <tr><td>${this.t("results.deltaT", "Delta T")}</td><td class="text-right font-mono" colspan="2">${eph?.delta_t?.toFixed(2) ?? "N/A"}${s}</td></tr>
                </tbody>
              </table>
              ${eph?.ephemeris_note ? `
              <div class="bg-warning/10 border border-warning/30 rounded-lg px-4 py-2 mx-4 mb-3 mt-2 text-sm">
                <span class="font-bold text-warning">⚠ Catatan:</span> ${eph.ephemeris_note}
              </div>
              ` : ''}
            </div>
          </div>
        </div>
      `;
    }

    // Fallback layout when no conjunction info available
    return `
      <div class="card bg-base-100 border border-base-300">
        <div class="card-body p-0">
          <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
            <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>
            <span>${this.t("ephemeris.timeInfo", "Time Information")}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t("ephemeris.parameter", "Parameter")}</th>
                  <th class="text-right">${this.t("ephemeris.value", "Value")}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t("results.conjunction", "Conjunction (Ijtima')")}</td><td class="text-right font-mono">${eph?.conjunction_date ?? "N/A"}</td></tr>
                <tr><td>${this.t("results.sunsetTime", "Sunset Time")}</td><td class="text-right font-mono text-primary font-bold">${eph?.sunset_time ?? "N/A"}</td></tr>
                <tr><td>${this.t("results.moonsetTime", "Moonset Time")}</td><td class="text-right font-mono">${eph?.moonset_time ?? "N/A"}</td></tr>
                <tr><td>${this.t("results.lagTime", "Lag Time")}</td><td class="text-right font-mono font-bold text-secondary">${eph?.lag_time ?? "N/A"}</td></tr>
                <tr><td>${this.t("results.deltaT", "Delta T")}</td><td class="text-right font-mono">${eph?.delta_t?.toFixed(2) ?? "N/A"}${s}</td></tr>
              </tbody>
            </table>
            ${eph?.ephemeris_note ? `
            <div class="bg-warning/10 border border-warning/30 rounded-lg px-4 py-2 mx-4 mb-3 mt-2 text-sm">
              <span class="font-bold text-warning">⚠ Catatan:</span> ${eph.ephemeris_note}
            </div>
            ` : ''}
          </div>
        </div>
      </div>
    `;
  }

  renderDistanceSection() {
    const eph = this.ephemerisData;
    const km = this.t("labels.km", "km");
    return `
      <div class="card bg-base-100 border border-base-300">
        <div class="card-body p-0">
          <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
            <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>
            <span>${this.t("ephemeris.distances", "Distances & Semidiameters")}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t("ephemeris.parameter", "Parameter")}</th>
                  <th class="text-right">${this.t("ephemeris.value", "Value")}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t("results.sunDistance", "Sun Distance")}</td><td class="text-right font-mono">${eph.sun_distance_km.toLocaleString()} ${km}</td></tr>
                <tr><td>${this.t("results.moonDistance", "Moon Distance")}</td><td class="text-right font-mono">${eph.moon_distance_km.toLocaleString()} ${km}</td></tr>
                <tr><td>${this.t("results.sunSemiDiameter", "Sun Semidiameter")}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_semidiameter_deg)}</td></tr>
                <tr><td>${this.t("results.moonSemiDiameter", "Moon Semidiameter")}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_semidiameter_deg)}</td></tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>
    `;
  }

  renderEclipticSection() {
    const eph = this.ephemerisData;
    return `
      <div class="card bg-base-100 border border-base-300">
        <div class="card-body p-0">
          <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
            <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1 4-10z"/></svg>
            <span>${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t("ephemeris.parameter", "Parameter")}</th>
                  <th class="text-right">${this.t("ephemeris.geocentric", "Geocentric")}</th>
                  <th class="text-right">${this.t("ephemeris.topocentric", "Topocentric")}</th>
                  <th class="text-right">${this.t("ephemeris.difference", "Difference")}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t("ephemeris.sunLongitude", "Sun Longitude")}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_longitude_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_longitude_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_longitude_topo - eph.sun_longitude_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.sunLatitude", "Sun Latitude")}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_latitude_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_latitude_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_latitude_topo - eph.sun_latitude_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.moonLongitude", "Moon Longitude")}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_longitude_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_longitude_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_longitude_topo - eph.moon_longitude_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.moonLatitude", "Moon Latitude")}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_latitude_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_latitude_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_latitude_topo - eph.moon_latitude_geo)}</td></tr>
                
                <tr class="bg-base-300/30 font-bold"><td colspan="4">${this.t("ephemeris.apparent", "Apparent Coordinates (with Nutation/Aberration)")}</td></tr>
                <tr><td>${this.t("ephemeris.sunLongitudeApp", "Apparent Sun Longitude")}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_longitude_apparent_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_longitude_apparent_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_longitude_apparent_topo - eph.sun_longitude_apparent_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.sunLatitudeApp", "Apparent Sun Latitude")}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_latitude_apparent_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_latitude_apparent_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_latitude_apparent_topo - eph.sun_latitude_apparent_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.moonLongitudeApp", "Apparent Moon Longitude")}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_longitude_apparent_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_longitude_apparent_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_longitude_apparent_topo - eph.moon_longitude_apparent_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.moonLatitudeApp", "Apparent Moon Latitude")}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_latitude_apparent_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_latitude_apparent_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_latitude_apparent_topo - eph.moon_latitude_apparent_geo)}</td></tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>
    `;
  }

  renderEquatorialSection() {
    const eph = this.ephemerisData;
    return `
      <div class="card bg-base-100 border border-base-300">
        <div class="card-body p-0">
          <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
            <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
            <span>${this.t("ephemeris.equatorialCoordinates", "Equatorial Coordinates")}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t("ephemeris.parameter", "Parameter")}</th>
                  <th class="text-right">${this.t("ephemeris.geocentric", "Geocentric")}</th>
                  <th class="text-right">${this.t("ephemeris.topocentric", "Topocentric")}</th>
                  <th class="text-right">${this.t("ephemeris.difference", "Difference")}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t("ephemeris.sunRA", "Sun RA")}</td><td class="text-right font-mono">${this.formatHMS(eph.sun_ra_geo)}</td><td class="text-right font-mono">${this.formatHMS(eph.sun_ra_topo)}</td><td class="text-right font-mono">${this.formatHMS(eph.sun_ra_topo - eph.sun_ra_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.sunDec", "Sun Dec")}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_dec_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_dec_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_dec_topo - eph.sun_dec_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.moonRA", "Moon RA")}</td><td class="text-right font-mono">${this.formatHMS(eph.moon_ra_geo)}</td><td class="text-right font-mono">${this.formatHMS(eph.moon_ra_topo)}</td><td class="text-right font-mono">${this.formatHMS(eph.moon_ra_topo - eph.moon_ra_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.moonDec", "Moon Dec")}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_dec_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_dec_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_dec_topo - eph.moon_dec_geo)}</td></tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>
    `;
  }

  renderHorizontalSection() {
    const eph = this.ephemerisData;
    return `
      <div class="card bg-base-100 border border-base-300">
        <div class="card-body p-0">
          <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
            <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7z"/><circle cx="12" cy="12" r="3"/></svg>
            <span>${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t("ephemeris.parameter", "Parameter")}</th>
                  <th class="text-right">${this.t("ephemeris.geocentric", "Geocentric")}</th>
                  <th class="text-right">${this.t("ephemeris.topocentric", "Topocentric")}</th>
                  <th class="text-right">${this.t("ephemeris.difference", "Difference")}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t("ephemeris.sunAltAirless", "Sun Alt (Airless)")}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_altitude_airless_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_altitude_airless_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_altitude_airless_topo - eph.sun_altitude_airless_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.sunAzimuth", "Sun Azimuth")}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_azimuth_airless_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_azimuth_airless_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_azimuth_airless_topo - eph.sun_azimuth_airless_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.moonAltAirless", "Moon Alt (Airless)")}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_altitude_airless_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_altitude_airless_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_altitude_airless_topo - eph.moon_altitude_airless_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.moonAzimuth", "Moon Azimuth")}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_azimuth_airless_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_azimuth_airless_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_azimuth_airless_topo - eph.moon_azimuth_airless_geo)}</td></tr>
                <tr class="bg-base-300/30 font-bold"><td colspan="4">${this.t("ephemeris.withRefraction", "With Refraction (Airy)")}</td></tr>
                <tr><td>${this.t("ephemeris.sunAltAiry", "Sun Alt (Airy)")}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_altitude_airy_geo)}</td><td class="text-right font-mono font-bold text-primary">${this.formatDMS(eph.sun_altitude_airy_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_altitude_airy_topo - eph.sun_altitude_airy_geo)}</td></tr>
                <tr><td>${this.t("ephemeris.moonAltAiry", "Moon Alt (Airy)")}</td><td class="text-right font-mono font-bold text-primary">${this.formatDMS(eph.moon_altitude_airy_geo)}</td><td class="text-right font-mono font-bold text-accent">${this.formatDMS(eph.moon_altitude_airy_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_altitude_airy_topo - eph.moon_altitude_airy_geo)}</td></tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>
    `;
  }

  renderCorrectionsSection() {
    const eph = this.ephemerisData;
    const sAttr = '"';
    const mAttr = "'";
    return `
      <div class="card bg-base-100 border border-base-300">
        <div class="card-body p-0">
          <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
            <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.25z"/></svg>
            <span>${this.t("ephemeris.corrections", "Corrections & Parallax")}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t("ephemeris.parameter", "Parameter")}</th>
                  <th class="text-right">${this.t("ephemeris.value", "Value")}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t("ephemeris.nutationLon", "Nutation Lon")}</td><td class="text-right font-mono">${eph.nutation_longitude.toFixed(2)}${sAttr}</td></tr>
                <tr><td>${this.t("ephemeris.nutationObl", "Nutation Obl")}</td><td class="text-right font-mono">${eph.nutation_obliquity.toFixed(2)}${sAttr}</td></tr>
                <tr><td>${this.t("ephemeris.sunAberration", "Sun Aberration")}</td><td class="text-right font-mono">${eph.sun_aberration.toFixed(2)}${sAttr}</td></tr>
                <tr><td>${this.t("ephemeris.sunRefraction", "Sun Refraction")}</td><td class="text-right font-mono">${(eph.sun_refraction || 0).toFixed(2)}${mAttr}</td></tr>
                <tr><td>${this.t("ephemeris.moonRefraction", "Moon Refraction")}</td><td class="text-right font-mono">${(eph.moon_refraction || 0).toFixed(2)}${mAttr}</td></tr>
                <tr><td>${this.t("ephemeris.sunHP", "Sun HP")}</td><td class="text-right font-mono">${(eph.sun_horizontal_parallax || 0).toFixed(2)}${sAttr}</td></tr>
                <tr><td>${this.t("ephemeris.moonHP", "Moon HP")}</td><td class="text-right font-mono">${(eph.moon_horizontal_parallax || 0).toFixed(2)}${mAttr}</td></tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>
    `;
  }

  formatDMS(degrees) {
    const isNegative = degrees < 0;
    const absDegrees = Math.abs(degrees);
    const deg = Math.floor(absDegrees);
    const minDecimal = (absDegrees - deg) * 60;
    const min = Math.floor(minDecimal);
    const sec = Math.round((minDecimal - min) * 60);

    const sign = isNegative ? "-" : "";
    return `${sign}${deg}° ${min.toString().padStart(2, "0")}' ${sec.toString().padStart(2, "0")}"`;
  }

  renderHilalDataSection() {
    const eph = this.ephemerisData;
    const sAttr = '"';
    const mAttr = "'";
    return `
      <div class="card bg-primary text-primary-content shadow-xl">
        <div class="card-body p-0">
          <div class="px-6 py-4 border-b border-white/20">
            <h3 class="text-xl font-bold flex items-center gap-2">
              <svg class="w-6 h-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a9 9 0 109 9c0-.46-.04-.92-.1-1.36a5.389 5.389 0 01-4.4 2.26 5.403 5.403 0 01-3.14-9.8c-.44-.06-.9-.1-1.36-.1z"/></svg>
              ${this.t("ephemeris.hilalVisibilityData", "Hilal Visibility Data (Detailed)")}
            </h3>
          </div>
          <div class="overflow-x-auto">
            <table class="table w-full text-primary-content border-none">
              <thead class="text-primary-content/70 border-b border-white/10">
                <tr>
                  <th class="bg-transparent">${this.t("ephemeris.parameter", "Parameter")}</th>
                  <th class="text-right bg-transparent">${this.t("ephemeris.geocentric", "Geocentric")}</th>
                  <th class="text-right bg-transparent">${this.t("ephemeris.topocentric", "Topocentric")}</th>
                  <th class="text-right bg-transparent">${this.t("ephemeris.difference", "Difference")}</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-white/5">
                <tr><td>${this.t("results.moonAge", "Moon Age")}</td><td class="text-right font-mono font-bold">${this.formatHours(eph.moon_age_hours_geo || 0)}</td><td class="text-right font-mono font-bold">${this.formatHours(eph.moon_age_hours_topo || 0)}</td><td class="text-right font-mono">${this.formatHours((eph.moon_age_hours_topo || 0) - (eph.moon_age_hours_geo || 0))}</td></tr>
                <tr><td>${this.t("results.elongation", "Elongation")}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.elongation_geo || 0)}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.elongation_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.elongation_topo || 0) - (eph.elongation_geo || 0))}</td></tr>
                <tr><td>${this.t("results.illumination", "Illumination")}</td><td class="text-right font-mono font-bold">${(eph.illumination_geo || 0).toFixed(2)}%</td><td class="text-right font-mono font-bold">${(eph.illumination_topo || 0).toFixed(2)}%</td><td class="text-right font-mono">${((eph.illumination_topo || 0) - (eph.illumination_geo || 0)).toFixed(2)}%</td></tr>
                <tr><td>${this.t("results.crescentWidth", "Crescent Width")}</td><td class="text-right font-mono font-bold">${this.formatDMS((eph.crescent_width_geo || 0) * 60)}${mAttr}</td><td class="text-right font-mono font-bold">${this.formatDMS((eph.crescent_width_topo || 0) * 60)}${mAttr}</td><td class="text-right font-mono">${this.formatDMS(((eph.crescent_width_topo || 0) - (eph.crescent_width_geo || 0)) * 60)}${mAttr}</td></tr>
                <tr><td colspan="4" class="opacity-50 h-2 px-0"></td></tr>
                <tr><td>${this.t("ephemeris.upperLimbAlt", "Upper Limb Altitude")}</td><td class="text-right font-mono">${this.formatDMS(eph.upper_limb_altitude_geo || 0)}</td><td class="text-right font-mono">${this.formatDMS(eph.upper_limb_altitude_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.upper_limb_altitude_topo || 0) - (eph.upper_limb_altitude_geo || 0))}</td></tr>
                <tr><td>${this.t("ephemeris.centerAlt", "Center Altitude")}</td><td class="text-right font-mono">${this.formatDMS(eph.center_altitude_geo || 0)}</td><td class="text-right font-mono">${this.formatDMS(eph.center_altitude_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.center_altitude_topo || 0) - (eph.center_altitude_geo || 0))}</td></tr>
                <tr><td>${this.t("ephemeris.lowerLimbAlt", "Lower Limb Altitude")}</td><td class="text-right font-mono">${this.formatDMS(eph.lower_limb_altitude_geo || 0)}</td><td class="text-right font-mono">${this.formatDMS(eph.lower_limb_altitude_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.lower_limb_altitude_topo || 0) - (eph.lower_limb_altitude_geo || 0))}</td></tr>
                <tr><td colspan="4" class="opacity-50 h-2 px-0"></td></tr>
                <tr><td>${this.t("ephemeris.relativeAlt", "Relative Altitude")}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.relative_altitude_geo || 0)}</td><td class="text-right font-mono font-bold text-accent">${this.formatDMS(eph.relative_altitude_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.relative_altitude_topo || 0) - (eph.relative_altitude_geo || 0))}</td></tr>
                <tr><td>${this.t("ephemeris.relativeAzim", "Relative Azimuth")}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.relative_azimuth_geo || 0)}</td><td class="text-right font-mono font-bold text-accent">${this.formatDMS(eph.relative_azimuth_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.relative_azimuth_topo || 0) - (eph.relative_azimuth_geo || 0))}</td></tr>
                <tr><td>${this.t("ephemeris.phaseAngle", "Phase Angle")}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.phase_angle_geo || 0)}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.phase_angle_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.phase_angle_topo || 0) - (eph.phase_angle_geo || 0))}</td></tr>
                <tr><td colspan="4" class="opacity-50 h-2 px-0"></td></tr>
                <tr><td>${this.t("ephemeris.arahHilal", "Arah Hilal")}</td><td class="text-right font-mono font-bold text-accent" colspan="3">${eph.arah_hilal_topo || "-"}</td></tr>
                <tr><td>${this.t("ephemeris.kedudukanHilal", "Kedudukan Hilal")}</td><td class="text-right font-mono font-bold text-accent" colspan="3">${eph.kedudukan_hilal_topo || "-"}</td></tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>
    `;
  }

  formatDMS(degrees) {
    const isNegative = degrees < 0;
    const absDegrees = Math.abs(degrees);
    const deg = Math.floor(absDegrees);
    const minDecimal = (absDegrees - deg) * 60;
    const min = Math.floor(minDecimal);
    const sec = Math.round((minDecimal - min) * 60);

    const sign = isNegative ? "-" : "";
    return `${sign}${deg}° ${min.toString().padStart(2, "0")}' ${sec.toString().padStart(2, "0")}"`;
  }

  formatHMS(degrees) {
    return this.formatRA(degrees);
  }

  formatRA(degrees) {
    const isNegative = degrees < 0;
    const absDegrees = (Math.abs(degrees) + 360) % 360;
    const hours = absDegrees / 15;
    const h = Math.floor(hours);
    const minDecimal = (hours - h) * 60;
    const m = Math.floor(minDecimal);
    const s = ((minDecimal - m) * 60).toFixed(2);

    const hLabel = this.t("labels.hoursShort", "h");
    const mLabel = this.t("labels.minutesShort", "m");
    const sLabel = this.t("labels.secondsShort", "s");

    const sign = isNegative ? "-" : "";
    return `${sign}${h}${hLabel} ${m.toString().padStart(2, "0")}${mLabel} ${s.toString().padStart(2, "0")}${sLabel}`;
  }

  formatHours(hours) {
    const isNegative = hours < 0;
    const absHours = Math.abs(hours);
    const h = Math.floor(absHours);
    const minDecimal = (absHours - h) * 60;
    const m = Math.floor(minDecimal);
    const s = Math.round((minDecimal - m) * 60);

    const hLabel = this.t("labels.hoursShort", "h");
    const mLabel = this.t("labels.minutesShort", "m");
    const sLabel = this.t("labels.secondsShort", "s");

    const sign = isNegative ? "-" : "";
    return `${sign}${h}${hLabel} ${m.toString().padStart(2, "0")}${mLabel} ${s.toString().padStart(2, "0")}${sLabel}`;
  }

  formatPercentage(value) {
    if (value === undefined || value === null) return "N/A";
    return `${Number(value).toFixed(2)}%`;
  }

  formatDate() {
    if (!this.observationDate) return "N/A";
    const date = new Date(
      this.observationDate.year,
      this.observationDate.month - 1,
      Math.floor(this.observationDate.day),
    );
    const locale = this.i18n.getLocale();
    return date.toLocaleDateString(locale, {
      weekday: "long",
      year: "numeric",
      month: "long",
      day: "numeric",
    });
  }

  formatLocation() {
    if (!this.locationData) return "N/A";
    return `${this.t("labels.latitude", "Lat")}: ${this.locationData.latitude.toFixed(4)}°, ${this.t("labels.longitude", "Lon")}: ${this.locationData.longitude.toFixed(4)}°`;
  }

  formatCoordinates() {
    if (!this.locationData) return "N/A";
    const latDir =
      this.locationData.latitude >= 0
        ? this.t("labels.north", "N")
        : this.t("labels.south", "S");
    const lonDir =
      this.locationData.longitude >= 0
        ? this.t("labels.east", "E")
        : this.t("labels.west", "W");
    const elev = this.t("labels.elevationShort", "Elev");
    const tz = this.t("labels.timezone", "TZ");
    return `${Math.abs(this.locationData.latitude).toFixed(4)}° ${latDir}, ${Math.abs(this.locationData.longitude).toFixed(4)}° ${lonDir}, ${elev}: ${this.locationData.elevation}m, ${tz}: GMT+${this.locationData.timezone}`;
  }

  async exportToTXT() {
    if (!this.ephemerisData) {
      alert("No ephemeris data to export");
      return;
    }

    // Check if we're in Tauri environment
    if (!window.__TAURI__) {
      alert(
        "Export functionality is only available in the desktop application",
      );
      return;
    }

    try {
      const { writeTextFile } = await import("@tauri-apps/plugin-fs");
      const { save } = await import("@tauri-apps/plugin-dialog");

      const eph = this.ephemerisData;
      const conjInfo = this.conjunctionInfo;
      const locationName =
        this.locationData && this.locationData.name
          ? this.locationData.name.toUpperCase()
          : this.t("labels.location", "MARKAZ PERHITUNGAN");
      const locationTimezone = this.locationData?.timezone ?? 0;

      // Helper to format date as "17 Februari 2026"
      const formatDateIndonesian = (date) => {
        const months = [
          "Januari",
          "Februari",
          "Maret",
          "April",
          "Mei",
          "Juni",
          "Juli",
          "Agustus",
          "September",
          "Oktober",
          "November",
          "Desember",
        ];
        const day = date.getDate();
        const month = months[date.getMonth()];
        const year = date.getFullYear();
        return `${day} ${month} ${year}`;
      };

      // Helper to format time as "19:01:02"
      const formatTime = (date) => {
        const h = date.getHours().toString().padStart(2, "0");
        const m = date.getMinutes().toString().padStart(2, "0");
        const s = date.getSeconds().toString().padStart(2, "0");
        return `${h}:${m}:${s}`;
      };

      // Format JD to Local Time string
      const formatJDLocal = (jd) => {
        if (!jd || !isFinite(jd)) return "N/A";
        const jdLocal = jd + locationTimezone / 24.0;
        const jd0 = 2451545.0;
        const daysSinceJ2000 = jdLocal - jd0;
        const date = new Date(2000, 0, 1, 12, 0, 0);
        date.setTime(date.getTime() + daysSinceJ2000 * 24 * 60 * 60 * 1000);
        return `${formatDateIndonesian(date)} ${formatTime(date)}`;
      };

      // Format JD to GMT/UTC string
      const formatJDGmt = (jd) => {
        if (!jd || !isFinite(jd)) return "N/A";
        const jd0 = 2451545.0;
        const daysSinceJ2000 = jd - jd0;
        const date = new Date(2000, 0, 1, 12, 0, 0);
        date.setTime(date.getTime() + daysSinceJ2000 * 24 * 60 * 60 * 1000);
        return `${formatDateIndonesian(date)} ${formatTime(date)}`;
      };

      // Format timezone offset
      const formatTimezone = (tz) => {
        if (tz === undefined || tz === null) return "";
        const sign = tz >= 0 ? "+" : "-";
        const absTz = Math.abs(tz);
        const hours = Math.floor(absTz);
        const minutes = Math.abs((absTz - hours) * 60);
        if (minutes > 0) {
          return `UTC${sign}${hours.toString().padStart(2, "0")}:${minutes.toString().padStart(2, "0")}`;
        }
        return `UTC${sign}${hours.toString().padStart(2, "0")}`;
      };

      // Format time difference
      const formatDiff = (hours) => {
        if (hours === undefined || hours === null) return "N/A";
        const sign = hours >= 0 ? "+" : "-";
        const absHours = Math.abs(hours);
        const h = Math.floor(absHours);
        const m = Math.floor((absHours - h) * 60);
        const s = Math.floor(((absHours - h) * 60 - m) * 60);
        return `${sign}${h}h ${m.toString().padStart(2, "0")}m ${s.toString().padStart(2, "0")}s`;
      };

      const tzStr = formatTimezone(locationTimezone);

      // Build conjunction info lines if available
      let conjunctionLines = [];
      if (conjInfo && conjInfo.geocentric && conjInfo.topocentric) {
        conjunctionLines = [
          "",
          "================================================================================",
          this.t("results.conjunctionInfo", "CONJUNCTION (IJTIMA) INFORMATION"),
          "================================================================================",
          `${this.t("results.conjunctionGeo", "Conjunction (Ijtima') Geocentric")} - Local Time:\t${formatJDLocal(conjInfo.geocentric.jd_utc)} ${tzStr}`,
          `${this.t("results.conjunctionGeo", "Conjunction (Ijtima') Geocentric")} - GMT:\t\t${formatJDGmt(conjInfo.geocentric.jd_utc)} GMT`,
          `${this.t("results.conjunctionTopo", "Conjunction (Ijtima') Topocentric")} - Local Time:\t${formatJDLocal(conjInfo.topocentric.jd_utc)} ${tzStr}`,
          `${this.t("results.conjunctionTopo", "Conjunction (Ijtima') Topocentric")} - GMT:\t\t${formatJDGmt(conjInfo.topocentric.jd_utc)} GMT`,
          `${this.t("results.timeDifference", "Time Difference (Topo - Geo)")}:\t\t${formatDiff(conjInfo.time_difference_hours)}`,
          "================================================================================",
          "",
        ];
      }

      const lines = [
        locationName,
        `"${this.t("results.title", "HILAL DATA")} :  ${this.formatDate()}   - ${locationName}"`,
        `\t\t\t    ${this.t("labels.location", "Calculation Location")}\t(Markaz)\t"${this.formatLocation()}"`,
        `\t\t\t    ${this.t("results.sunsetTime", "Sunset Time")}\t${this.t("results.sunsetTime", "At Sunset")}\t"${eph.sunset_time} ${this.t("labels.localTimeShort", "LT")}"`,
        `\t\t\t    ${this.t("results.julianDay", "Julian Date (JD)")}\t${this.t("results.sunsetTime", "At Time of Calculation")}\t${eph.julian_date || "N/A"}`,
        `\t\t\t    ${this.t("results.deltaT", "Delta T")}\tD T (${this.t("results.sunsetTime", "At Time of Calculation")})\t${eph.delta_t.toFixed(2)} ${this.t("labels.secondsShort", "s")}`,
        `\t\t\t    ${this.t("results.sunset", "Sunset")}\tSunset\t${eph.sunset_time} ${this.t("labels.localTimeShort", "LT")}`,
        `\t\t\t    ${this.t("results.moonset", "Moonset")}\tMoonset\t${eph.moonset_time} ${this.t("labels.localTimeShort", "LT")}`,
        `\t\t\t    ${this.t("results.lagTime", "Lag Time")}\tLag Time\t${eph.lag_time}`,
        `\t\t\t    ${this.t("results.sunDistance", "Sun Distance")}\tSun's Distance from the Earth\t${(eph.sun_distance_km || 0).toFixed(3)} ${this.t("labels.km", "km")}`,
        `\t\t\t    ${this.t("results.moonDistance", "Moon Distance")}\tMoon's Distance from the Earth\t${(eph.moon_distance_km || 0).toFixed(3)} ${this.t("labels.km", "km")}`,
        ...conjunctionLines,
        "",
        `\t\t${this.t("labels.ephemeris", "Ephemeris")}\t\t\t${this.t("ephemeris.geocentric", "Geocentric")}\t${this.t("ephemeris.topocentric", "Topocentric")}\t${this.t("ephemeris.difference", "Difference")}`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t1\t    ${this.t("ephemeris.conjunctionTime", "Conjunction Time")}\tConjunction\t${eph.conjunction_date}\t${eph.conjunction_date_topo}\t${eph.conjunction_diff}`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t\t\t${eph.sunset_time} ${this.t("labels.localTimeShort", "LT")}\t${eph.moonset_time} ${this.t("labels.localTimeShort", "LT")}`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t2\t    ${this.t("ephemeris.sunSemidiameter", "Sun Semidiameter")}\tSun's Semidiameter\t${this.formatDMS(eph.sun_semidiameter_deg)}\t${this.formatDMS(eph.sun_semidiameter_deg)}\t-0° 00' 00"`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t3\t    ${this.t("ephemeris.moonSemidiameter", "Moon Semidiameter")}\tMoon's Semidiameter\t${this.formatDMS(eph.moon_semidiameter_deg)}\t${this.formatDMS(eph.moon_semidiameter_deg)}\t-0° 00' 00"`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t4\t    ${this.t("ephemeris.sunLongitude", "Sun Longitude")}\tSun's Longitude\t${this.formatDMS(eph.sun_longitude_geo)}\t${this.formatDMS(eph.sun_longitude_topo)}\t${this.formatDMS(eph.sun_longitude_topo - eph.sun_longitude_geo)}`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t5\t    ${this.t("ephemeris.sunLatitude", "Sun Latitude")}\tSun's Latitude\t${this.formatDMS(eph.sun_latitude_geo)}\t${this.formatDMS(eph.sun_latitude_topo)}\t${this.formatDMS(eph.sun_latitude_topo - eph.sun_latitude_geo)}`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t6\t    ${this.t("ephemeris.moonlongitude", "Moon Longitude")}\tMoon's Longitude\t${this.formatDMS(eph.moon_longitude_geo)}\t${this.formatDMS(eph.moon_longitude_topo)}\t${this.formatDMS(eph.moon_longitude_topo - eph.moon_longitude_geo)}`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t7\t    ${this.t("ephemeris.moonLatitude", "Moon Latitude")}\tMoon's Latitude\t${this.formatDMS(eph.moon_latitude_geo)}\t${this.formatDMS(eph.moon_latitude_topo)}\t${this.formatDMS(eph.moon_latitude_topo - eph.moon_latitude_geo)}`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t8\t    ${this.t("ephemeris.apparentCorrection", "Apparent Correction")}\tApparent Correction`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t8a\t-  ${this.t("ephemeris.nutationLon", "Nutation Lon")}\t- Nutation in Longitude\t${(eph.nutation_longitude || 0).toFixed(2)}"`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t8b\t-  ${this.t("ephemeris.nutationObl", "Nutation Obl")}\t- Nutation in Obliquity\t${(eph.nutation_obliquity || 0).toFixed(2)}"`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t8c\t- ${this.t("ephemeris.sunAberration", "Sun Aberration")}\t    - Sun's Aberration\t${(eph.sun_aberration || 0).toFixed(2)}"`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t9\t    ${this.t("ephemeris.apparentSunLongitude", "Apparent Sun Longitude")}\tApparent Sun's Longitude\t${this.formatDMS(eph.sun_longitude_apparent_geo)}\t${this.formatDMS(eph.sun_longitude_apparent_topo)}\t${this.formatDMS(eph.sun_longitude_apparent_topo - eph.sun_longitude_apparent_geo)}`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t10\t    ${this.t("ephemeris.apparentSunLatitude", "Apparent Sun Latitude")}\tApparent Sun's Latitude\t${this.formatDMS(eph.sun_latitude_apparent_geo)}\t${this.formatDMS(eph.sun_latitude_apparent_topo)}\t${this.formatDMS(eph.sun_latitude_apparent_topo - eph.sun_latitude_apparent_geo)}`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t11\t    ${this.t("ephemeris.apparentMoonLongitude", "Apparent Moon Longitude")}\tApparent Moon's Longitude\t${this.formatDMS(eph.moon_longitude_apparent_geo)}\t${this.formatDMS(eph.moon_longitude_apparent_topo)}\t${this.formatDMS(eph.moon_longitude_apparent_topo - eph.moon_longitude_apparent_geo)}`,
        `${this.t("ephemeris.eclipticCoordinates", "Ecliptic Coordinates")}\tAirless\t12\t    ${this.t("ephemeris.apparentMoonLatitude", "Apparent Moon Latitude")}\tApparent Moon's Latitude\t${this.formatDMS(eph.moon_latitude_apparent_geo)}\t${this.formatDMS(eph.moon_latitude_apparent_topo)}\t${this.formatDMS(eph.moon_latitude_apparent_topo - eph.moon_latitude_apparent_geo)}`,
        `${this.t("ephemeris.equatorialCoordinates", "Equatorial Coordinates")}\tAirless\t13\t    ${this.t("ephemeris.sunDec", "Sun Dec")}\tSun's Declination\t${this.formatDMS(eph.sun_dec_geo)}\t${this.formatDMS(eph.sun_dec_topo)}\t${this.formatDMS(eph.sun_dec_topo - eph.sun_dec_geo)}`,
        `${this.t("ephemeris.equatorialCoordinates", "Equatorial Coordinates")}\tAirless\t14\t    ${this.t("ephemeris.sunRA", "Sun RA")}\tSun's Right Ascension\t${this.formatHMS(eph.sun_ra_geo)}\t${this.formatHMS(eph.sun_ra_topo)}\t${this.formatHMS(eph.sun_ra_topo - eph.sun_ra_geo)}`,
        `${this.t("ephemeris.equatorialCoordinates", "Equatorial Coordinates")}\tAirless\t15\t    ${this.t("ephemeris.moonDec", "Moon Dec")}\tMoon's Declination\t${this.formatDMS(eph.moon_dec_geo)}\t${this.formatDMS(eph.moon_dec_topo)}\t${this.formatDMS(eph.moon_dec_topo - eph.moon_dec_geo)}`,
        `${this.t("ephemeris.equatorialCoordinates", "Equatorial Coordinates")}\tAirless\t16\t    ${this.t("ephemeris.moonRA", "Moon RA")}\tMoon's Right Ascension\t${this.formatHMS(eph.moon_ra_geo)}\t${this.formatHMS(eph.moon_ra_topo)}\t${this.formatHMS(eph.moon_ra_topo - eph.moon_ra_geo)}`,
        `${this.t("ephemeris.equatorialCoordinates", "Equatorial Coordinates")}\tAirless\t17\t    ${this.t("ephemeris.apparentSunDec", "Apparent Sun Dec")}\tApparent Sun's Declination\t${this.formatDMS(eph.sun_dec_apparent_geo)}\t${this.formatDMS(eph.sun_dec_topo)}\t${this.formatDMS(eph.sun_dec_topo - eph.sun_dec_apparent_geo)}`,
        `${this.t("ephemeris.equatorialCoordinates", "Equatorial Coordinates")}\tAirless\t18\t    ${this.t("ephemeris.apparentSunRA", "Apparent Sun RA")}\tApparent Sun's Right Ascension\t${this.formatHMS(eph.sun_ra_apparent_geo)}\t${this.formatHMS(eph.sun_ra_topo)}\t${this.formatHMS(eph.sun_ra_topo - eph.sun_ra_apparent_geo)}`,
        `${this.t("ephemeris.equatorialCoordinates", "Equatorial Coordinates")}\tAirless\t19\t    ${this.t("ephemeris.apparentMoonDec", "Apparent Moon Dec")}\tApparent Moon's Declination\t${this.formatDMS(eph.moon_dec_apparent_geo)}\t${this.formatDMS(eph.moon_dec_topo)}\t${this.formatDMS(eph.moon_dec_topo - eph.moon_dec_apparent_geo)}`,
        `${this.t("ephemeris.equatorialCoordinates", "Equatorial Coordinates")}\tAirless\t20\t    ${this.t("ephemeris.apparentMoonRA", "Apparent Moon RA")}\tApparent Moon's Right Ascension\t${this.formatHMS(eph.moon_ra_apparent_geo)}\t${this.formatHMS(eph.moon_ra_topo)}\t${this.formatHMS(eph.moon_ra_topo - eph.moon_ra_apparent_geo)}`,
        `${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}\tAirless\t21\t    ${this.t("ephemeris.sunAltAirless", "Sun Alt (Airless)")}\tSun's Altitude\t${this.formatDMS(eph.sun_altitude_airless_geo)}\t${this.formatDMS(eph.sun_altitude_airless_topo)}\t${this.formatDMS(eph.sun_altitude_airless_topo - eph.sun_altitude_airless_geo)}`,
        `${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}\tAirless\t22\t    ${this.t("ephemeris.sunAzimuth", "Sun Azimuth")}\tSun's Azimuth\t${this.formatDMS(eph.sun_azimuth_airless_geo)}\t${this.formatDMS(eph.sun_azimuth_airless_topo)}\t${this.formatDMS(eph.sun_azimuth_airless_topo - eph.sun_azimuth_airless_geo)}`,
        `${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}\tAirless\t23\t    ${this.t("ephemeris.moonAltAirless", "Moon Alt (Airless)")}\tMoon's Altitude\t${this.formatDMS(eph.moon_altitude_airless_geo)}\t${this.formatDMS(eph.moon_altitude_airless_topo)}\t${this.formatDMS(eph.moon_altitude_airless_topo - eph.moon_altitude_airless_geo)}`,
        `${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}\tAirless\t24\t    ${this.t("ephemeris.moonAzimuth", "Moon Azimuth")}\tMoon's Azimuth\t${this.formatDMS(eph.moon_azimuth_airless_geo)}\t${this.formatDMS(eph.moon_azimuth_airless_topo)}\t${this.formatDMS(eph.moon_azimuth_airless_topo - eph.moon_azimuth_airless_geo)}`,
        `${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}\tAirless\t25\t    ${this.t("ephemeris.apparentSunAlt", "Apparent Sun Alt")}\tApparent Sun's Altitude\t${this.formatDMS(eph.sun_altitude_apparent_airless_geo)}\t${this.formatDMS(eph.sun_altitude_apparent_airless_topo)}\t${this.formatDMS(eph.sun_altitude_apparent_airless_topo - eph.sun_altitude_apparent_airless_geo)}`,
        `${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}\tAirless\t26\t    ${this.t("ephemeris.apparentSunAzim", "Apparent Sun Azim")}\tApparent Sun's Azimuth\t${this.formatDMS(eph.sun_azimuth_apparent_airless_geo)}\t${this.formatDMS(eph.sun_azimuth_apparent_airless_topo)}\t${this.formatDMS(eph.sun_azimuth_apparent_airless_topo - eph.sun_azimuth_apparent_airless_geo)}`,
        `${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}\tAirless\t27\t    ${this.t("ephemeris.apparentMoonAlt", "Apparent Moon Alt")}\tApparent Moon's Altitude\t${this.formatDMS(eph.moon_altitude_apparent_airless_geo)}\t${this.formatDMS(eph.moon_altitude_apparent_airless_topo)}\t${this.formatDMS(eph.moon_altitude_apparent_airless_topo - eph.moon_altitude_apparent_airless_geo)}`,
        `${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}\tAirless\t28\t    ${this.t("ephemeris.apparentMoonAzim", "Apparent Moon Azim")}\tApparent Moon's Azimuth\t${this.formatDMS(eph.moon_azimuth_apparent_airless_geo)}\t${this.formatDMS(eph.moon_azimuth_apparent_airless_topo)}\t${this.formatDMS(eph.moon_azimuth_apparent_airless_topo - eph.moon_azimuth_apparent_airless_geo)}"`,
        `${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}\tAiry\t29\t    ${this.t("ephemeris.sunAltAiry", "Sun Alt (Airy)")}\tAiry Apparent Sun's Altitude\t${this.formatDMS(eph.sun_altitude_airy_geo)}\t${this.formatDMS(eph.sun_altitude_airy_topo)}\t${this.formatDMS(eph.sun_altitude_airy_topo - eph.sun_altitude_airy_geo)}"`,
        `${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}\tAiry\t30\t    - ${this.t("ephemeris.sunRefraction", "Sun Refraction")}\tRefraction of the Sun\t${(eph.sun_refraction || 0).toFixed(2)}'`,
        `${this.t("ephemeris.horizontalCoordinates", "Horizontal Coordinates")}\tAiry\t31\t    ${this.t("ephemeris.moonAltAiry", "Moon Alt (Airy)")}\tAiry Apparent Moon's Altitude\t${this.formatDMS(eph.moon_altitude_airy_geo)}\t${this.formatDMS(eph.moon_altitude_airy_topo)}\t${this.formatDMS(eph.moon_altitude_airy_topo - eph.moon_altitude_airy_geo)}"`,
        `${this.t("labels.horizontalCoordinates", "Koordinat Horizon")}\tAiry\t32\t    - ${this.t("results.moonRefraction", "Koreksi refraksi")}\tRefraction of the Moon\t${(eph.moon_refraction || 0).toFixed(2)}'`,
        `${this.t("labels.corrections", "Koreksi")}\t \t33\t    - ${this.t("results.sunHorizontalParallax", "Horizontal Parallax Matahari")}\tSun's Horizontal Parallax\t${(eph.sun_horizontal_parallax || 0).toFixed(2)}"`,
        `${this.t("labels.corrections", "Koreksi")}\t \t34\t    - ${this.t("results.moonHorizontalParallax", "Horizontal Parallax Bulan")}\tMoon's Horizontal Parallax\t${(eph.moon_horizontal_parallax || 0).toFixed(2)}'`,
        "",
        `\t\t\t\t\t\t${this.t("labels.geocentric", "Geosentrik")}\t${this.t("labels.topocentric", "Toposentrik")}\t${this.t("labels.difference", "Selisih")}`,
        `${this.t("results.moonAge", "Umur Hilal")}\t\t\t\t\t${this.formatHours(eph.moon_age_hours_geo)}\t${this.formatHours(eph.moon_age_hours_topo)}\t${this.formatHours((eph.moon_age_hours_topo || 0) - (eph.moon_age_hours_geo || 0))}`,
        `${this.t("results.elongation", "Elongasi")}\t\t\t\t\t${this.formatDMS(eph.elongation_geo || 0)}\t${this.formatDMS(eph.elongation_topo || 0)}\t${this.formatDMS((eph.elongation_topo || 0) - (eph.elongation_geo || 0))}`,
        `${this.t("results.illumination", "Iluminasi")}\t\t\t\t\t${(eph.illumination_geo || 0).toFixed(2)}%\t${(eph.illumination_topo || 0).toFixed(2)}%\t${((eph.illumination_topo || 0) - (eph.illumination_geo || 0)).toFixed(2)}%`,
        `${this.t("results.crescentWidth", "Lebar Sabit")}\t\t\t\t\t${this.formatDMS((eph.crescent_width_geo || 0) * 60)}'\t${this.formatDMS((eph.crescent_width_topo || 0) * 60)}'\t${this.formatDMS(((eph.crescent_width_topo || 0) - (eph.crescent_width_geo || 0)) * 60)}'`,
        `${this.t("ephemeris.upperLimbAlt", "Tinggi Piringan Atas")}\t\t\t\t\t${this.formatDMS(eph.upper_limb_altitude_geo || 0)}\t${this.formatDMS(eph.upper_limb_altitude_topo || 0)}\t${this.formatDMS((eph.upper_limb_altitude_topo || 0) - (eph.upper_limb_altitude_geo || 0))}`,
        `${this.t("ephemeris.centerAlt", "Tinggi Pusat Piringan")}\t\t\t\t\t${this.formatDMS(eph.center_altitude_geo || 0)}\t${this.formatDMS(eph.center_altitude_topo || 0)}\t${this.formatDMS((eph.center_altitude_topo || 0) - (eph.center_altitude_geo || 0))}`,
        `${this.t("ephemeris.lowerLimbAlt", "Tinggi Piringan Bawah")}\t\t\t\t\t${this.formatDMS(eph.lower_limb_altitude_geo || 0)}\t${this.formatDMS(eph.lower_limb_altitude_topo || 0)}\t${this.formatDMS((eph.lower_limb_altitude_topo || 0) - (eph.lower_limb_altitude_geo || 0))}`,
        `${this.t("results.relativeAltitude", "Tinggi Relatif")}\t\t\t\t\t${this.formatDMS(eph.relative_altitude_geo || 0)}\t${this.formatDMS(eph.relative_altitude_topo || 0)}\t${this.formatDMS((eph.relative_altitude_topo || 0) - (eph.relative_altitude_geo || 0))}`,
        `${this.t("results.relativeAzimuth", "Azimuth Relatif")}\t\t\t\t\t${this.formatDMS(eph.relative_azimuth_geo || 0)}\t${this.formatDMS(eph.relative_azimuth_topo || 0)}\t${this.formatDMS((eph.relative_azimuth_topo || 0) - (eph.relative_azimuth_geo || 0))}`,
        `${this.t("results.phaseAngle", "Sudut Fase")}\t\t\t\t\t${this.formatDMS(eph.phase_angle_geo || 0)}\t${this.formatDMS(eph.phase_angle_topo || 0)}\t${this.formatDMS((eph.phase_angle_topo || 0) - (eph.phase_angle_geo || 0))}`,
        `${this.t("ephemeris.arahHilal", "Arah Hilal")}\t\t\t\t\t-\t${eph.arah_hilal_topo || "-"}\t-`,
        `${this.t("ephemeris.kedudukanHilal", "Kedudukan Hilal")}\t\t\t\t\t-\t${eph.kedudukan_hilal_topo || "-"}\t-`,
        `${this.t("ephemeris.keadaanHilal", "Keadaan Hilal")}\t\t\t\t\t-\t-\t-`,
        "",
      ];
      const fileContent = lines.join("\n");

      const file = await save({
        filters: [
          {
            name: "Text Files",
            extensions: ["txt"],
          },
        ],
      });

      if (file) {
        await writeTextFile(file, fileContent);
        alert("File berhasil disimpan");
      }
    } catch (error) {
      console.error("Failed to export TXT:", error);
      alert("Gagal mengekspor data: " + error.message);
    }
  }

  async exportToCSV() {
    if (!this.ephemerisData) {
      alert("No ephemeris data to export");
      return;
    }

    if (!window.__TAURI__) {
      alert(
        "Export functionality is only available in the desktop application",
      );
      return;
    }

    try {
      const { writeTextFile } = await import("@tauri-apps/plugin-fs");
      const { save } = await import("@tauri-apps/plugin-dialog");

      const eph = this.ephemerisData;
      const locationTimezone = this.locationData?.timezone ?? 0;

      // Helper functions (duplicated from exportToTXT for safety)
      const formatDMS = (degrees) => this.formatDMS(degrees);
      const formatHMS = (degrees) => this.formatHMS(degrees);
      const formatHours = (hours) => this.formatHours(hours);

      // CSV Helper to escape fields
      const q = (str) => {
        if (str === undefined || str === null) return "";
        const s = String(str).replace(/"/g, '""');
        return `"${s}"`;
      };

      let lines = [];

      // Header
      lines.push(
        [
          q("Parameter"),
          q("Geocentric"),
          q("Topocentric"),
          q("Difference"),
        ].join(","),
      );

      // Data Rows - Header info
      lines.push(
        [
          q("Location"),
          q(this.locationData?.name || "Unknown"),
          q(""),
          q(""),
        ].join(","),
      );
      lines.push([q("Date"), q(this.formatDate()), q(""), q("")].join(","));
      lines.push(
        [q("Coordinates"), q(this.formatLocation()), q(""), q("")].join(","),
      );
      lines.push(
        [q("Sunset Time"), q(eph.sunset_time), q(""), q("")].join(","),
      );
      lines.push(
        [q("Moonset Time"), q(eph.moonset_time), q(""), q("")].join(","),
      );
      lines.push([q("Lag Time"), q(eph.lag_time), q(""), q("")].join(","));
      lines.push(
        [
          q("Julian Date"),
          q(eph.julian_date?.toString() || ""),
          q(""),
          q(""),
        ].join(","),
      );
      lines.push(
        [
          q("Delta T"),
          q((eph.delta_t?.toFixed(2) || "0") + " s"),
          q(""),
          q(""),
        ].join(","),
      );
      lines.push(
        [
          q("Sun Distance"),
          q((eph.sun_distance_km || 0).toFixed(3) + " km"),
          q(""),
          q(""),
        ].join(","),
      );
      lines.push(
        [
          q("Moon Distance"),
          q((eph.moon_distance_km || 0).toFixed(3) + " km"),
          q(""),
          q(""),
        ].join(","),
      );
      lines.push([q(""), q(""), q(""), q("")].join(","));

      // Ephemeris Data
      lines.push(
        [
          q("Parameter"),
          q("Geocentric"),
          q("Topocentric"),
          q("Difference"),
        ].join(","),
      );
      lines.push(
        [
          q("Conjunction Time"),
          q(eph.conjunction_date),
          q(eph.conjunction_date_topo),
          q(eph.conjunction_diff),
        ].join(","),
      );
      lines.push(
        [
          q("Sun Semidiameter"),
          q(formatDMS(eph.sun_semidiameter_deg)),
          q(formatDMS(eph.sun_semidiameter_deg)),
          q("-0° 00' 00\""),
        ].join(","),
      );
      lines.push(
        [
          q("Moon Semidiameter"),
          q(formatDMS(eph.moon_semidiameter_deg)),
          q(formatDMS(eph.moon_semidiameter_deg)),
          q("-0° 00' 00\""),
        ].join(","),
      );

      lines.push(
        [
          q("Sun Longitude"),
          q(formatDMS(eph.sun_longitude_geo)),
          q(formatDMS(eph.sun_longitude_topo)),
          q(formatDMS(eph.sun_longitude_topo - eph.sun_longitude_geo)),
        ].join(","),
      );
      lines.push(
        [
          q("Sun Latitude"),
          q(formatDMS(eph.sun_latitude_geo)),
          q(formatDMS(eph.sun_latitude_topo)),
          q(formatDMS(eph.sun_latitude_topo - eph.sun_latitude_geo)),
        ].join(","),
      );
      lines.push(
        [
          q("Moon Longitude"),
          q(formatDMS(eph.moon_longitude_geo)),
          q(formatDMS(eph.moon_longitude_topo)),
          q(formatDMS(eph.moon_longitude_topo - eph.moon_longitude_geo)),
        ].join(","),
      );
      lines.push(
        [
          q("Moon Latitude"),
          q(formatDMS(eph.moon_latitude_geo)),
          q(formatDMS(eph.moon_latitude_topo)),
          q(formatDMS(eph.moon_latitude_topo - eph.moon_latitude_geo)),
        ].join(","),
      );

      lines.push(
        [
          q("Apparent Sun Longitude"),
          q(formatDMS(eph.sun_longitude_apparent_geo)),
          q(formatDMS(eph.sun_longitude_apparent_topo)),
          q(
            formatDMS(
              eph.sun_longitude_apparent_topo - eph.sun_longitude_apparent_geo,
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Apparent Sun Latitude"),
          q(formatDMS(eph.sun_latitude_apparent_geo)),
          q(formatDMS(eph.sun_latitude_apparent_topo)),
          q(
            formatDMS(
              eph.sun_latitude_apparent_topo - eph.sun_latitude_apparent_geo,
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Apparent Moon Longitude"),
          q(formatDMS(eph.moon_longitude_apparent_geo)),
          q(formatDMS(eph.moon_longitude_apparent_topo)),
          q(
            formatDMS(
              eph.moon_longitude_apparent_topo -
                eph.moon_longitude_apparent_geo,
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Apparent Moon Latitude"),
          q(formatDMS(eph.moon_latitude_apparent_geo)),
          q(formatDMS(eph.moon_latitude_apparent_topo)),
          q(
            formatDMS(
              eph.moon_latitude_apparent_topo - eph.moon_latitude_apparent_geo,
            ),
          ),
        ].join(","),
      );

      lines.push(
        [
          q("Nutation Longitude"),
          q(""),
          q((eph.nutation_longitude || 0).toFixed(2) + '"'),
          q(""),
        ].join(","),
      );
      lines.push(
        [
          q("Nutation Obliquity"),
          q(""),
          q((eph.nutation_obliquity || 0).toFixed(2) + '"'),
          q(""),
        ].join(","),
      );
      lines.push(
        [
          q("Sun Aberration"),
          q(""),
          q((eph.sun_aberration || 0).toFixed(2) + '"'),
          q(""),
        ].join(","),
      );

      lines.push(
        [
          q("Sun Declination"),
          q(formatDMS(eph.sun_dec_geo)),
          q(formatDMS(eph.sun_dec_topo)),
          q(formatDMS(eph.sun_dec_topo - eph.sun_dec_geo)),
        ].join(","),
      );
      lines.push(
        [
          q("Sun Right Ascension"),
          q(formatHMS(eph.sun_ra_geo)),
          q(formatHMS(eph.sun_ra_topo)),
          q(formatHMS(eph.sun_ra_topo - eph.sun_ra_geo)),
        ].join(","),
      );
      lines.push(
        [
          q("Moon Declination"),
          q(formatDMS(eph.moon_dec_geo)),
          q(formatDMS(eph.moon_dec_topo)),
          q(formatDMS(eph.moon_dec_topo - eph.moon_dec_geo)),
        ].join(","),
      );
      lines.push(
        [
          q("Moon Right Ascension"),
          q(formatHMS(eph.moon_ra_geo)),
          q(formatHMS(eph.moon_ra_topo)),
          q(formatHMS(eph.moon_ra_topo - eph.moon_ra_geo)),
        ].join(","),
      );

      lines.push(
        [
          q("Apparent Sun Declination"),
          q(formatDMS(eph.sun_dec_apparent_geo)),
          q(formatDMS(eph.sun_dec_apparent_topo)),
          q(formatDMS(eph.sun_dec_apparent_topo - eph.sun_dec_apparent_geo)),
        ].join(","),
      );
      lines.push(
        [
          q("Apparent Sun Right Ascension"),
          q(formatHMS(eph.sun_ra_apparent_geo)),
          q(formatHMS(eph.sun_ra_apparent_topo)),
          q(formatHMS(eph.sun_ra_apparent_topo - eph.sun_ra_apparent_geo)),
        ].join(","),
      );
      lines.push(
        [
          q("Apparent Moon Declination"),
          q(formatDMS(eph.moon_dec_apparent_geo)),
          q(formatDMS(eph.moon_dec_apparent_topo)),
          q(formatDMS(eph.moon_dec_apparent_topo - eph.moon_dec_apparent_geo)),
        ].join(","),
      );
      lines.push(
        [
          q("Apparent Moon Right Ascension"),
          q(formatHMS(eph.moon_ra_apparent_geo)),
          q(formatHMS(eph.moon_ra_apparent_topo)),
          q(formatHMS(eph.moon_ra_apparent_topo - eph.moon_ra_apparent_geo)),
        ].join(","),
      );

      lines.push(
        [
          q("Sun Altitude (Airless)"),
          q(formatDMS(eph.sun_altitude_airless_geo)),
          q(formatDMS(eph.sun_altitude_airless_topo)),
          q(
            formatDMS(
              eph.sun_altitude_airless_topo - eph.sun_altitude_airless_geo,
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Sun Azimuth"),
          q(formatDMS(eph.sun_azimuth_airless_geo)),
          q(formatDMS(eph.sun_azimuth_airless_topo)),
          q(
            formatDMS(
              eph.sun_azimuth_airless_topo - eph.sun_azimuth_airless_geo,
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Moon Altitude (Airless)"),
          q(formatDMS(eph.moon_altitude_airless_geo)),
          q(formatDMS(eph.moon_altitude_airless_topo)),
          q(
            formatDMS(
              eph.moon_altitude_airless_topo - eph.moon_altitude_airless_geo,
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Moon Azimuth"),
          q(formatDMS(eph.moon_azimuth_airless_geo)),
          q(formatDMS(eph.moon_azimuth_airless_topo)),
          q(
            formatDMS(
              eph.moon_azimuth_airless_topo - eph.moon_azimuth_airless_geo,
            ),
          ),
        ].join(","),
      );

      lines.push(
        [
          q("Apparent Sun Altitude"),
          q(formatDMS(eph.sun_altitude_apparent_airless_geo)),
          q(formatDMS(eph.sun_altitude_apparent_airless_topo)),
          q(
            formatDMS(
              eph.sun_altitude_apparent_airless_topo -
                eph.sun_altitude_apparent_airless_geo,
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Apparent Sun Azimuth"),
          q(formatDMS(eph.sun_azimuth_apparent_airless_geo)),
          q(formatDMS(eph.sun_azimuth_apparent_airless_topo)),
          q(
            formatDMS(
              eph.sun_azimuth_apparent_airless_topo -
                eph.sun_azimuth_apparent_airless_geo,
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Apparent Moon Altitude"),
          q(formatDMS(eph.moon_altitude_apparent_airless_geo)),
          q(formatDMS(eph.moon_altitude_apparent_airless_topo)),
          q(
            formatDMS(
              eph.moon_altitude_apparent_airless_topo -
                eph.moon_altitude_apparent_airless_geo,
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Apparent Moon Azimuth"),
          q(formatDMS(eph.moon_azimuth_apparent_airless_geo)),
          q(formatDMS(eph.moon_azimuth_apparent_airless_topo)),
          q(
            formatDMS(
              eph.moon_azimuth_apparent_airless_topo -
                eph.moon_azimuth_apparent_airless_geo,
            ),
          ),
        ].join(","),
      );

      lines.push(
        [
          q("Sun Altitude (Airy)"),
          q(formatDMS(eph.sun_altitude_airy_geo)),
          q(formatDMS(eph.sun_altitude_airy_topo)),
          q(formatDMS(eph.sun_altitude_airy_topo - eph.sun_altitude_airy_geo)),
        ].join(","),
      );
      lines.push(
        [
          q("Sun Refraction"),
          q(""),
          q((eph.sun_refraction || 0).toFixed(2) + "'"),
          q(""),
        ].join(","),
      );
      lines.push(
        [
          q("Moon Altitude (Airy)"),
          q(formatDMS(eph.moon_altitude_airy_geo)),
          q(formatDMS(eph.moon_altitude_airy_topo)),
          q(
            formatDMS(eph.moon_altitude_airy_topo - eph.moon_altitude_airy_geo),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Moon Refraction"),
          q(""),
          q((eph.moon_refraction || 0).toFixed(2) + "'"),
          q(""),
        ].join(","),
      );
      lines.push(
        [
          q("Sun Horizontal Parallax"),
          q(""),
          q((eph.sun_horizontal_parallax || 0).toFixed(2) + '"'),
          q(""),
        ].join(","),
      );
      lines.push(
        [
          q("Moon Horizontal Parallax"),
          q(""),
          q((eph.moon_horizontal_parallax || 0).toFixed(2) + "'"),
          q(""),
        ].join(","),
      );

      lines.push(
        [
          q("Moon Age"),
          q(formatHours(eph.moon_age_hours_geo)),
          q(formatHours(eph.moon_age_hours_topo)),
          q(
            formatHours(
              (eph.moon_age_hours_topo || 0) - (eph.moon_age_hours_geo || 0),
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Elongation"),
          q(formatDMS(eph.elongation_geo || 0)),
          q(formatDMS(eph.elongation_topo || 0)),
          q(formatDMS((eph.elongation_topo || 0) - (eph.elongation_geo || 0))),
        ].join(","),
      );
      lines.push(
        [
          q("Illumination"),
          q((eph.illumination_geo || 0).toFixed(2) + "%"),
          q((eph.illumination_topo || 0).toFixed(2) + "%"),
          q(
            (
              (eph.illumination_topo || 0) - (eph.illumination_geo || 0)
            ).toFixed(2) + "%",
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Crescent Width"),
          q(formatDMS((eph.crescent_width_geo || 0) * 60)),
          q(formatDMS((eph.crescent_width_topo || 0) * 60)),
          q(
            formatDMS(
              ((eph.crescent_width_topo || 0) - (eph.crescent_width_geo || 0)) *
                60,
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Upper Limb Altitude"),
          q(formatDMS(eph.upper_limb_altitude_geo || 0)),
          q(formatDMS(eph.upper_limb_altitude_topo || 0)),
          q(
            formatDMS(
              (eph.upper_limb_altitude_topo || 0) -
                (eph.upper_limb_altitude_geo || 0),
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Center Altitude"),
          q(formatDMS(eph.center_altitude_geo || 0)),
          q(formatDMS(eph.center_altitude_topo || 0)),
          q(
            formatDMS(
              (eph.center_altitude_topo || 0) - (eph.center_altitude_geo || 0),
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Lower Limb Altitude"),
          q(formatDMS(eph.lower_limb_altitude_geo || 0)),
          q(formatDMS(eph.lower_limb_altitude_topo || 0)),
          q(
            formatDMS(
              (eph.lower_limb_altitude_topo || 0) -
                (eph.lower_limb_altitude_geo || 0),
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Relative Altitude"),
          q(formatDMS(eph.relative_altitude_geo || 0)),
          q(formatDMS(eph.relative_altitude_topo || 0)),
          q(
            formatDMS(
              (eph.relative_altitude_topo || 0) -
                (eph.relative_altitude_geo || 0),
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Relative Azimuth"),
          q(formatDMS(eph.relative_azimuth_geo || 0)),
          q(formatDMS(eph.relative_azimuth_topo || 0)),
          q(
            formatDMS(
              (eph.relative_azimuth_topo || 0) -
                (eph.relative_azimuth_geo || 0),
            ),
          ),
        ].join(","),
      );
      lines.push(
        [
          q("Phase Angle"),
          q(formatDMS(eph.phase_angle_geo || 0)),
          q(formatDMS(eph.phase_angle_topo || 0)),
          q(
            formatDMS((eph.phase_angle_topo || 0) - (eph.phase_angle_geo || 0)),
          ),
        ].join(","),
      );

      lines.push(
        [q("Arah Hilal"), q("-"), q(eph.arah_hilal_topo || "-"), q("-")].join(
          ",",
        ),
      );
      lines.push(
        [
          q("Kedudukan Hilal"),
          q("-"),
          q(eph.kedudukan_hilal_topo || "-"),
          q("-"),
        ].join(","),
      );
      lines.push([q("Keadaan Hilal"), q("-"), q("-"), q("-")].join(","));

      const fileContent = lines.join("\n");

      const file = await save({
        filters: [
          {
            name: "CSV Files",
            extensions: ["csv"],
          },
        ],
      });

      if (file) {
        await writeTextFile(file, fileContent);
        alert("File berhasil disimpan");
      }
    } catch (error) {
      console.error("Failed to export CSV:", error);
      alert("Gagal mengekspor data: " + error.message);
    }
  }

  generateHilalTXT(fullTitleFormatted) {
    let txt = `name[tspan]${fullTitleFormatted}[/tspan]\n`;
    txt += "hourcount[hourcount]10[/hourcount]\n";

    // Complete ephemeris calculations and insert missing data points
    // Note: Previous implementation contained invalid code and has been removed.
    if (this.ephemerisData) {
      // Placeholder logic
    }
    return txt;
  }

  generateHilalCSV(fullTitleFormatted) {
    // Placeholder for future implementation
    console.warn("generateHilalCSV not implemented");
  }
}

customElements.define("detailed-ephemeris-display", DetailedEphemerisDisplay);
