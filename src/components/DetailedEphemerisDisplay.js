// Detailed Ephemeris Display Component - VB6-like Output
// Shows complete astronomical data matching VB6 calculation output

import { i18n } from '../services/i18n.js';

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
      console.error('❌ Error rendering DetailedEphemerisDisplay:', error);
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
    window.addEventListener('language-changed', () => {
      console.log('🔄 DetailedEphemerisDisplay: Language changed, re-rendering');
      if (this.ephemerisData) {
        this.renderEphemerisTableAndUpdateDOM();
      } else {
        // Re-render the entire component including header and buttons
        this.render();
      }
    });
  }

  renderEphemerisTableAndUpdateDOM() {
    const content = this.querySelector('#ephemeris-content');
    if (content) {
      content.innerHTML = this.renderEphemerisTable();
    }
    // Also update the header and buttons text
    this.updateStaticText();
  }

  updateStaticText() {
    // Update header title
    const header = this.querySelector('h3');
    if (header) {
      header.innerHTML = `
        <svg class="w-6 h-6 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="20" x2="18" y2="10"/><line x1="12" y1="20" x2="12" y2="4"/><line x1="6" y1="20" x2="6" y2="14"/></svg>
        ${this.t('tabLabels.ephemeris', 'Detailed Ephemeris Data')}
      `;
    }
    // Update buttons
    const exportTxtBtn = this.querySelector('#export-ephemeris-txt');
    const exportCsvBtn = this.querySelector('#export-ephemeris-csv');
    const printBtn = this.querySelector('#print-ephemeris');
    
    if (exportTxtBtn) {
      exportTxtBtn.innerHTML = `
        <svg class="w-4 h-4" viewBox="0 0 24 24" fill="currentColor"><path d="M14 2H6c-1.1 0-1.99.9-1.99 2L4 20c0 1.1.89 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm2 16H8v-2h8v2zm0-4H8v-2h8v2zm-3-5V3.5L18.5 9H13z"/></svg>
        ${this.t('export.saveTXT', 'Save TXT')}
      `;
    }
    if (exportCsvBtn) {
      exportCsvBtn.innerHTML = `
        <svg class="w-4 h-4" viewBox="0 0 24 24" fill="currentColor"><path d="M14 2H6c-1.1 0-1.99.9-1.99 2L4 20c0 1.1.89 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm2 16H8v-2h8v2zm0-4H8v-2h8v2zm-3-5V3.5L18.5 9H13z"/></svg>
        ${this.t('export.saveCSV', 'Save CSV')}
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
    
    const sign = isNegative ? '-' : '';
    return `${sign}${h}h ${m.toString().padStart(2, '0')}m ${s.toString().padStart(2, '0')}s`;
  }

  render() {
    this.innerHTML = `
      <div class="ephemeris-display">
        <h3 class="flex items-center gap-2">
          <svg class="w-6 h-6 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="20" x2="18" y2="10"/><line x1="12" y1="20" x2="12" y2="4"/><line x1="6" y1="20" x2="6" y2="14"/></svg>
          ${this.t('ephemeris.title', 'Detailed Ephemeris Data')}
        </h3>
        
        <div id="ephemeris-content" class="ephemeris-content">
          <div class="no-data">
            <p><svg class="w-5 h-5 inline mr-1 opacity-60" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="2" width="16" height="20" rx="2" ry="2"/><line x1="8" y1="6" x2="16" y2="6"/><line x1="8" y1="10" x2="16" y2="10"/><line x1="8" y1="14" x2="16" y2="14"/><line x1="8" y1="18" x2="16" y2="18"/></svg> ${this.t('messages.noData', 'Perform a calculation to see detailed ephemeris data')}</p>
          </div>
        </div>

        <div class="flex flex-wrap gap-2 mt-4 pt-4 border-t border-base-300">
          <button id="export-ephemeris-txt" class="btn btn-outline btn-sm btn-info gap-2">
            <svg class="w-4 h-4" viewBox="0 0 24 24" fill="currentColor"><path d="M14 2H6c-1.1 0-1.99.9-1.99 2L4 20c0 1.1.89 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm2 16H8v-2h8v2zm0-4H8v-2h8v2zm-3-5V3.5L18.5 9H13z"/></svg>
            ${this.t('export.saveTXT', 'Save TXT')}
          </button>
          <button id="export-ephemeris-csv" class="btn btn-outline btn-sm btn-success gap-2">
            <svg class="w-4 h-4" viewBox="0 0 24 24" fill="currentColor"><path d="M14 2H6c-1.1 0-1.99.9-1.99 2L4 20c0 1.1.89 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm2 16H8v-2h8v2zm0-4H8v-2h8v2zm-3-5V3.5L18.5 9H13z"/></svg>
            ${this.t('export.saveCSV', 'Save CSV')}
          </button>
          <button id="print-ephemeris" class="btn btn-outline btn-sm btn-ghost gap-2">
            <svg class="w-4 h-4" viewBox="0 0 24 24" fill="currentColor"><path d="M19 8H5c-1.66 0-3 1.34-3 3v6h4v4h12v-4h4v-6c0-1.66-1.34-3-3-3zm-3 11H8v-5h8v5zm3-7c-.55 0-1-.45-1-1s.45-1 1-1 1 .45 1 1-.45 1-1 1zm-1-9H6v4h12V3z"/></svg>
            ${this.t('buttons.print', 'Print')}
          </button>
        </div>
      </div>
    `;

    this.setupEventListeners();
  }

  setupEventListeners() {
    const exportTxtBtn = this.querySelector('#export-ephemeris-txt');
    const exportCsvBtn = this.querySelector('#export-ephemeris-csv');
    const printBtn = this.querySelector('#print-ephemeris');

    if (exportTxtBtn) {
      exportTxtBtn.addEventListener('click', () => this.exportToTXT());
    }

    if (exportCsvBtn) {
      exportCsvBtn.addEventListener('click', () => this.exportToCSV());
    }

    if (printBtn) {
      printBtn.addEventListener('click', () => this.printEphemeris());
    }
  }

  updateData(result) {
    try {
      // Validate input
      if (!result) {
        console.warn('⚠️ No result provided to DetailedEphemerisDisplay');
        this.renderNoData();
        return;
      }

      this.ephemerisData = result.ephemeris;
      this.locationData = result.location;
      this.observationDate = result.observation_date;
      this.conjunctionInfo = result.conjunction_info;
      
      const content = this.querySelector('#ephemeris-content');
      
      if (!content) {
        console.error('❌ Ephemeris content element not found');
        return;
      }

      if (!this.ephemerisData) {
        content.innerHTML = `
          <div class="no-data">
            <p><svg class="w-5 h-5 text-error inline mr-1" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="15" y1="9" x2="9" y2="15"/><line x1="9" y1="9" x2="15" y2="15"/></svg> ${this.t('messages.noData', 'No ephemeris data available')}</p>
          </div>
        `;
        return;
      }

      content.innerHTML = this.renderEphemerisTable();
    } catch (error) {
      console.error('❌ Error updating ephemeris data:', error);
      const content = this.querySelector('#ephemeris-content');
      if (content) {
        content.innerHTML = `
          <div class="error-state">
            <p><svg class="w-5 h-5 text-error inline mr-1" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="15" y1="9" x2="9" y2="15"/><line x1="9" y1="9" x2="15" y2="15"/></svg> ${this.t('messages.error', 'Error displaying ephemeris data')}</p>
            <p>${error.message}</p>
          </div>
        `;
      }
    }
  }

  renderNoData() {
    const content = this.querySelector('#ephemeris-content');
    if (content) {
      content.innerHTML = `
        <div class="no-data">
          <p><svg class="w-5 h-5 inline mr-1 opacity-60" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="2" width="16" height="20" rx="2" ry="2"/><line x1="8" y1="6" x2="16" y2="6"/><line x1="8" y1="10" x2="16" y2="10"/><line x1="8" y1="14" x2="16" y2="14"/><line x1="8" y1="18" x2="16" y2="18"/></svg> ${this.t('messages.noData', 'Perform a calculation to see detailed ephemeris data')}</p>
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
              ${this.t('app.title', 'HISAB HILAL')} - ${this.formatDate()}
            </h4>
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4 mt-2 opacity-80 text-sm">
              <p class="flex items-center gap-1">
                <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 10c0 7-9 13-9 13s-9-6-9-13a9 9 0 0 1 18 0z"/><circle cx="12" cy="10" r="3"/></svg>
                <strong>${this.t('labels.location', 'Location')}:</strong> ${this.formatLocation()}
              </p>
              <p class="flex items-center gap-1">
                <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>
                <strong>${this.t('labels.coordinates', 'Coordinates')}:</strong> ${this.formatCoordinates()}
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
    const s = this.t('labels.secondsShort', 's');
    
    // Get conjunction info from parent result if available
    const conjInfo = this.conjunctionInfo;
    
    // Get location timezone for local time conversion
    const locationTimezone = this.locationData?.timezone ?? 0;
    
    // Helper to format date as "17 Februari 2026"
    const formatDateIndonesian = (date) => {
      const months = ['Januari', 'Februari', 'Maret', 'April', 'Mei', 'Juni', 
                      'Juli', 'Agustus', 'September', 'Oktober', 'November', 'Desember'];
      const day = date.getDate();
      const month = months[date.getMonth()];
      const year = date.getFullYear();
      return `${day} ${month} ${year}`;
    };
    
    // Helper to format time as "19:01:02"
    const formatTime = (date) => {
      const h = date.getHours().toString().padStart(2, '0');
      const m = date.getMinutes().toString().padStart(2, '0');
      const s = date.getSeconds().toString().padStart(2, '0');
      return `${h}:${m}:${s}`;
    };
    
    // Format JD to Local Time string (using location timezone) - format: "17 Februari 2026 19:01:02"
    const formatJDLocal = (jd) => {
      if (!jd || !isFinite(jd)) return 'N/A';
      // JD is in UTC, add timezone to get local time
      const jdLocal = jd + (locationTimezone / 24.0);
      const jd0 = 2451545.0;
      const daysSinceJ2000 = jdLocal - jd0;
      const date = new Date(2000, 0, 1, 12, 0, 0);
      date.setTime(date.getTime() + daysSinceJ2000 * 24 * 60 * 60 * 1000);
      return `${formatDateIndonesian(date)} ${formatTime(date)}`;
    };
    
    // Format JD to GMT/UTC string - format: "17 Februari 2026 12:01:02"
    const formatJDGmt = (jd) => {
      if (!jd || !isFinite(jd)) return 'N/A';
      const jd0 = 2451545.0;
      const daysSinceJ2000 = jd - jd0;
      const date = new Date(2000, 0, 1, 12, 0, 0);
      date.setTime(date.getTime() + daysSinceJ2000 * 24 * 60 * 60 * 1000);
      return `${formatDateIndonesian(date)} ${formatTime(date)}`;
    };
    
    // Format timezone offset - format: "UTC+07:00"
    const formatTimezone = (tz) => {
      if (tz === undefined || tz === null) return '';
      const sign = tz >= 0 ? '+' : '-';
      const absTz = Math.abs(tz);
      const hours = Math.floor(absTz);
      const minutes = Math.abs((absTz - hours) * 60);
      if (minutes > 0) {
        return `UTC${sign}${hours.toString().padStart(2, '0')}:${minutes.toString().padStart(2, '0')}`;
      }
      return `UTC${sign}${hours.toString().padStart(2, '0')}`;
    };
    
    // Format time difference
    const formatDiff = (hours) => {
      if (hours === undefined || hours === null) return 'N/A';
      const sign = hours >= 0 ? '+' : '-';
      const absHours = Math.abs(hours);
      const h = Math.floor(absHours);
      const m = Math.floor((absHours - h) * 60);
      const s = Math.floor(((absHours - h) * 60 - m) * 60);
      return `${sign}${h}h ${m.toString().padStart(2, '0')}m ${s.toString().padStart(2, '0')}s`;
    };
    
    const tzStr = formatTimezone(locationTimezone);
    
    if (conjInfo) {
      // New layout: Separate rows for Geocentric and Topocentric, each with Local Time and GMT
      return `
        <div class="card bg-base-100 border border-base-300">
          <div class="card-body p-0">
            <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
              <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>
              <span>${this.t('ephemeris.timeInfo', 'Time Information')}</span>
            </div>
            <div class="overflow-x-auto">
              <table class="table table-zebra table-sm w-full">
                <thead>
                  <tr>
                    <th>${this.t('ephemeris.parameter', 'Parameter')}</th>
                    <th class="text-right">${this.t('ephemeris.localTime', 'Local Time')}</th>
                    <th class="text-right">${this.t('ephemeris.gmt', 'GMT/UTC')}</th>
                  </tr>
                </thead>
                <tbody>
                  <tr class="bg-primary/5">
                    <td class="font-bold">${this.t('results.conjunctionGeo', "Conjunction (Ijtima') Geocentric")}</td>
                    <td class="text-right font-mono">${formatJDLocal(conjInfo.geocentric.jd_utc)} ${tzStr}</td>
                    <td class="text-right font-mono text-secondary">${formatJDGmt(conjInfo.geocentric.jd_utc)} GMT</td>
                  </tr>
                  <tr class="bg-primary/5">
                    <td class="font-bold">${this.t('results.conjunctionTopo', "Conjunction (Ijtima') Topocentric")}</td>
                    <td class="text-right font-mono">${formatJDLocal(conjInfo.topocentric.jd_utc)} ${tzStr}</td>
                    <td class="text-right font-mono text-secondary">${formatJDGmt(conjInfo.topocentric.jd_utc)} GMT</td>
                  </tr>
                  <tr>
                    <td class="font-medium">${this.t('results.timeDifference', 'Time Difference (Topo - Geo)')}</td>
                    <td class="text-right font-mono text-accent font-bold" colspan="2">${formatDiff(conjInfo.time_difference_hours)}</td>
                  </tr>
                  <tr><td>${this.t('results.sunsetTime', 'Sunset Time')}</td><td class="text-right font-mono text-primary font-bold" colspan="2">${eph?.sunset_time ?? 'N/A'}</td></tr>
                  <tr><td>${this.t('results.moonsetTime', 'Moonset Time')}</td><td class="text-right font-mono" colspan="2">${eph?.moonset_time ?? 'N/A'}</td></tr>
                  <tr><td>${this.t('results.lagTime', 'Lag Time')}</td><td class="text-right font-mono font-bold text-secondary" colspan="2">${eph?.lag_time ?? 'N/A'}</td></tr>
                  <tr><td>${this.t('results.deltaT', 'Delta T')}</td><td class="text-right font-mono" colspan="2">${eph?.delta_t?.toFixed(2) ?? 'N/A'}${s}</td></tr>
                </tbody>
              </table>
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
            <span>${this.t('ephemeris.timeInfo', 'Time Information')}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t('ephemeris.parameter', 'Parameter')}</th>
                  <th class="text-right">${this.t('ephemeris.value', 'Value')}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t('results.conjunction', "Conjunction (Ijtima')")}</td><td class="text-right font-mono">${eph?.conjunction_date ?? 'N/A'}</td></tr>
                <tr><td>${this.t('results.sunsetTime', 'Sunset Time')}</td><td class="text-right font-mono text-primary font-bold">${eph?.sunset_time ?? 'N/A'}</td></tr>
                <tr><td>${this.t('results.moonsetTime', 'Moonset Time')}</td><td class="text-right font-mono">${eph?.moonset_time ?? 'N/A'}</td></tr>
                <tr><td>${this.t('results.lagTime', 'Lag Time')}</td><td class="text-right font-mono font-bold text-secondary">${eph?.lag_time ?? 'N/A'}</td></tr>
                <tr><td>${this.t('results.deltaT', 'Delta T')}</td><td class="text-right font-mono">${eph?.delta_t?.toFixed(2) ?? 'N/A'}${s}</td></tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>
    `;
  }

  renderDistanceSection() {
    const eph = this.ephemerisData;
    const km = this.t('labels.km', 'km');
    return `
      <div class="card bg-base-100 border border-base-300">
        <div class="card-body p-0">
          <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
            <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>
            <span>${this.t('ephemeris.distances', 'Distances & Semidiameters')}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t('ephemeris.parameter', 'Parameter')}</th>
                  <th class="text-right">${this.t('ephemeris.value', 'Value')}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t('results.sunDistance', 'Sun Distance')}</td><td class="text-right font-mono">${eph.sun_distance_km.toLocaleString()} ${km}</td></tr>
                <tr><td>${this.t('results.moonDistance', 'Moon Distance')}</td><td class="text-right font-mono">${eph.moon_distance_km.toLocaleString()} ${km}</td></tr>
                <tr><td>${this.t('results.sunSemiDiameter', 'Sun Semidiameter')}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_semidiameter_deg)}</td></tr>
                <tr><td>${this.t('results.moonSemiDiameter', 'Moon Semidiameter')}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_semidiameter_deg)}</td></tr>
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
      <div class="card bg-base-100 border border-base-300 xl:col-span-2">
        <div class="card-body p-0">
          <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
            <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>
            <span>${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t('ephemeris.parameter', 'Parameter')}</th>
                  <th class="text-right">${this.t('ephemeris.geocentric', 'Geocentric')}</th>
                  <th class="text-right">${this.t('ephemeris.topocentric', 'Topocentric')}</th>
                  <th class="text-right">${this.t('ephemeris.difference', 'Difference')}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t('ephemeris.sunLongitude', 'Sun Longitude')}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_longitude_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_longitude_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_longitude_topo - eph.sun_longitude_geo)}</td></tr>
                <tr><td>${this.t('ephemeris.sunLatitude', 'Sun Latitude')}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_latitude_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_latitude_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_latitude_topo - eph.sun_latitude_geo)}</td></tr>
                <tr><td>${this.t('ephemeris.moonLongitude', 'Moon Longitude')}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_longitude_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_longitude_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_longitude_topo - eph.moon_longitude_geo)}</td></tr>
                <tr><td>${this.t('ephemeris.moonLatitude', 'Moon Latitude')}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_latitude_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_latitude_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_latitude_topo - eph.moon_latitude_geo)}</td></tr>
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
      <div class="card bg-base-100 border border-base-300 xl:col-span-2">
        <div class="card-body p-0">
          <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
            <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
            <span>${this.t('ephemeris.equatorialCoordinates', 'Equatorial Coordinates')}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t('ephemeris.parameter', 'Parameter')}</th>
                  <th class="text-right">${this.t('ephemeris.geocentric', 'Geocentric')}</th>
                  <th class="text-right">${this.t('ephemeris.topocentric', 'Topocentric')}</th>
                  <th class="text-right">${this.t('ephemeris.difference', 'Difference')}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t('ephemeris.sunRA', 'Sun RA')}</td><td class="text-right font-mono">${this.formatHMS(eph.sun_ra_geo)}</td><td class="text-right font-mono">${this.formatHMS(eph.sun_ra_topo)}</td><td class="text-right font-mono">${this.formatHMS(eph.sun_ra_topo - eph.sun_ra_geo)}</td></tr>
                <tr><td>${this.t('ephemeris.sunDec', 'Sun Dec')}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_dec_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_dec_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_dec_topo - eph.sun_dec_geo)}</td></tr>
                <tr><td>${this.t('ephemeris.moonRA', 'Moon RA')}</td><td class="text-right font-mono">${this.formatHMS(eph.moon_ra_geo)}</td><td class="text-right font-mono">${this.formatHMS(eph.moon_ra_topo)}</td><td class="text-right font-mono">${this.formatHMS(eph.moon_ra_topo - eph.moon_ra_geo)}</td></tr>
                <tr><td>${this.t('ephemeris.moonDec', 'Moon Dec')}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_dec_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_dec_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_dec_topo - eph.moon_dec_geo)}</td></tr>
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
      <div class="card bg-base-100 border border-base-300 xl:col-span-2">
        <div class="card-body p-0">
          <div class="bg-base-300/50 px-4 py-2 font-bold flex items-center gap-2 rounded-t-xl border-b border-base-300 shadow-sm">
            <svg class="w-4 h-4 text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7z"/><circle cx="12" cy="12" r="3"/></svg>
            <span>${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t('ephemeris.parameter', 'Parameter')}</th>
                  <th class="text-right">${this.t('ephemeris.geocentric', 'Geocentric')}</th>
                  <th class="text-right">${this.t('ephemeris.topocentric', 'Topocentric')}</th>
                  <th class="text-right">${this.t('ephemeris.difference', 'Difference')}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t('ephemeris.sunAltAirless', 'Sun Alt (Airless)')}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_altitude_airless_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_altitude_airless_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_altitude_airless_topo - eph.sun_altitude_airless_geo)}</td></tr>
                <tr><td>${this.t('ephemeris.sunAzimuth', 'Sun Azimuth')}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_azimuth_airless_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_azimuth_airless_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_azimuth_airless_topo - eph.sun_azimuth_airless_geo)}</td></tr>
                <tr><td>${this.t('ephemeris.moonAltAirless', 'Moon Alt (Airless)')}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_altitude_airless_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_altitude_airless_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_altitude_airless_topo - eph.moon_altitude_airless_geo)}</td></tr>
                <tr><td>${this.t('ephemeris.moonAzimuth', 'Moon Azimuth')}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_azimuth_airless_geo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_azimuth_airless_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_azimuth_airless_topo - eph.moon_azimuth_airless_geo)}</td></tr>
                <tr class="bg-base-300/30 font-bold"><td colspan="4">${this.t('ephemeris.withRefraction', 'With Refraction (Airy)')}</td></tr>
                <tr><td>${this.t('ephemeris.sunAltAiry', 'Sun Alt (Airy)')}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_altitude_airy_geo)}</td><td class="text-right font-mono font-bold text-primary">${this.formatDMS(eph.sun_altitude_airy_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.sun_altitude_airy_topo - eph.sun_altitude_airy_geo)}</td></tr>
                <tr><td>${this.t('ephemeris.moonAltAiry', 'Moon Alt (Airy)')}</td><td class="text-right font-mono font-bold text-primary">${this.formatDMS(eph.moon_altitude_airy_geo)}</td><td class="text-right font-mono font-bold text-accent">${this.formatDMS(eph.moon_altitude_airy_topo)}</td><td class="text-right font-mono">${this.formatDMS(eph.moon_altitude_airy_topo - eph.moon_altitude_airy_geo)}</td></tr>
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
            <span>${this.t('ephemeris.corrections', 'Corrections & Parallax')}</span>
          </div>
          <div class="overflow-x-auto">
            <table class="table table-zebra table-sm w-full">
              <thead>
                <tr>
                  <th>${this.t('ephemeris.parameter', 'Parameter')}</th>
                  <th class="text-right">${this.t('ephemeris.value', 'Value')}</th>
                </tr>
              </thead>
              <tbody>
                <tr><td>${this.t('ephemeris.nutationLon', 'Nutation Lon')}</td><td class="text-right font-mono">${eph.nutation_longitude.toFixed(2)}${sAttr}</td></tr>
                <tr><td>${this.t('ephemeris.nutationObl', 'Nutation Obl')}</td><td class="text-right font-mono">${eph.nutation_obliquity.toFixed(2)}${sAttr}</td></tr>
                <tr><td>${this.t('ephemeris.sunAberration', 'Sun Aberration')}</td><td class="text-right font-mono">${eph.sun_aberration.toFixed(2)}${sAttr}</td></tr>
                <tr><td>${this.t('ephemeris.sunRefraction', 'Sun Refraction')}</td><td class="text-right font-mono">${(eph.sun_refraction || 0).toFixed(2)}${mAttr}</td></tr>
                <tr><td>${this.t('ephemeris.moonRefraction', 'Moon Refraction')}</td><td class="text-right font-mono">${(eph.moon_refraction || 0).toFixed(2)}${mAttr}</td></tr>
                <tr><td>${this.t('ephemeris.sunHP', 'Sun HP')}</td><td class="text-right font-mono">${(eph.sun_horizontal_parallax || 0).toFixed(2)}${sAttr}</td></tr>
                <tr><td>${this.t('ephemeris.moonHP', 'Moon HP')}</td><td class="text-right font-mono">${(eph.moon_horizontal_parallax || 0).toFixed(2)}${mAttr}</td></tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>
    `;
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
              ${this.t('ephemeris.hilalVisibilityData', 'Hilal Visibility Data (Detailed)')}
            </h3>
          </div>
          <div class="overflow-x-auto">
            <table class="table w-full text-primary-content border-none">
              <thead class="text-primary-content/70 border-b border-white/10">
                <tr>
                  <th class="bg-transparent">${this.t('ephemeris.parameter', 'Parameter')}</th>
                  <th class="text-right bg-transparent">${this.t('ephemeris.geocentric', 'Geocentric')}</th>
                  <th class="text-right bg-transparent">${this.t('ephemeris.topocentric', 'Topocentric')}</th>
                  <th class="text-right bg-transparent">${this.t('ephemeris.difference', 'Difference')}</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-white/5">
                <tr><td>${this.t('results.moonAge', 'Moon Age')}</td><td class="text-right font-mono font-bold">${this.formatHours(eph.moon_age_hours_geo || 0)}</td><td class="text-right font-mono font-bold">${this.formatHours(eph.moon_age_hours_topo || 0)}</td><td class="text-right font-mono">${this.formatHours((eph.moon_age_hours_topo || 0) - (eph.moon_age_hours_geo || 0))}</td></tr>
                <tr><td>${this.t('results.elongation', 'Elongation')}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.elongation_geo || 0)}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.elongation_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.elongation_topo || 0) - (eph.elongation_geo || 0))}</td></tr>
                <tr><td>${this.t('results.illumination', 'Illumination')}</td><td class="text-right font-mono font-bold">${(eph.illumination_geo || 0).toFixed(2)}%</td><td class="text-right font-mono font-bold">${(eph.illumination_topo || 0).toFixed(2)}%</td><td class="text-right font-mono">${((eph.illumination_topo || 0) - (eph.illumination_geo || 0)).toFixed(2)}%</td></tr>
                <tr><td>${this.t('results.crescentWidth', 'Crescent Width')}</td><td class="text-right font-mono font-bold">${this.formatDMS((eph.crescent_width_geo || 0) * 60)}${mAttr}</td><td class="text-right font-mono font-bold">${this.formatDMS((eph.crescent_width_topo || 0) * 60)}${mAttr}</td><td class="text-right font-mono">${this.formatDMS(((eph.crescent_width_topo || 0) - (eph.crescent_width_geo || 0)) * 60)}${mAttr}</td></tr>
                <tr><td>${this.t('results.elongAst', 'Elongation Ast Term')}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.elongation_ast_geo || 0)}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.elongation_ast_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.elongation_ast_topo || 0) - (eph.elongation_ast_geo || 0))}</td></tr>
                <tr><td colspan="4" class="opacity-50 h-2 px-0"></td></tr>
                <tr><td>${this.t('ephemeris.upperLimbAlt', 'Upper Limb Altitude')}</td><td class="text-right font-mono">${this.formatDMS(eph.upper_limb_altitude_geo || 0)}</td><td class="text-right font-mono">${this.formatDMS(eph.upper_limb_altitude_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.upper_limb_altitude_topo || 0) - (eph.upper_limb_altitude_geo || 0))}</td></tr>
                <tr><td>${this.t('ephemeris.centerAlt', 'Center Altitude')}</td><td class="text-right font-mono">${this.formatDMS(eph.center_altitude_geo || 0)}</td><td class="text-right font-mono">${this.formatDMS(eph.center_altitude_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.center_altitude_topo || 0) - (eph.center_altitude_geo || 0))}</td></tr>
                <tr><td>${this.t('ephemeris.lowerLimbAlt', 'Lower Limb Altitude')}</td><td class="text-right font-mono">${this.formatDMS(eph.lower_limb_altitude_geo || 0)}</td><td class="text-right font-mono">${this.formatDMS(eph.lower_limb_altitude_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.lower_limb_altitude_topo || 0) - (eph.lower_limb_altitude_geo || 0))}</td></tr>
                <tr><td colspan="4" class="opacity-50 h-2 px-0"></td></tr>
                <tr><td>${this.t('ephemeris.relativeAlt', 'Relative Altitude')}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.relative_altitude_geo || 0)}</td><td class="text-right font-mono font-bold text-accent">${this.formatDMS(eph.relative_altitude_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.relative_altitude_topo || 0) - (eph.relative_altitude_geo || 0))}</td></tr>
                <tr><td>${this.t('ephemeris.relativeAzim', 'Relative Azimuth')}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.relative_azimuth_geo || 0)}</td><td class="text-right font-mono font-bold text-accent">${this.formatDMS(eph.relative_azimuth_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.relative_azimuth_topo || 0) - (eph.relative_azimuth_geo || 0))}</td></tr>
                <tr><td>${this.t('ephemeris.phaseAngle', 'Phase Angle')}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.phase_angle_geo || 0)}</td><td class="text-right font-mono font-bold">${this.formatDMS(eph.phase_angle_topo || 0)}</td><td class="text-right font-mono">${this.formatDMS((eph.phase_angle_topo || 0) - (eph.phase_angle_geo || 0))}</td></tr>
                <tr><td colspan="4" class="opacity-50 h-2 px-0"></td></tr>
                <tr><td>${this.t('ephemeris.arahHilal', 'Arah Hilal')}</td><td class="text-right font-mono font-bold text-accent" colspan="3">${eph.arah_hilal_topo || '-'}</td></tr>
                <tr><td>${this.t('ephemeris.kedudukanHilal', 'Kedudukan Hilal')}</td><td class="text-right font-mono font-bold text-accent" colspan="3">${eph.kedudukan_hilal_topo || '-'}</td></tr>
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
    
    const sign = isNegative ? '-' : '';
    return `${sign}${deg}° ${min.toString().padStart(2, '0')}' ${sec.toString().padStart(2, '0')}"`;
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
    
    const hLabel = this.t('labels.hoursShort', 'h');
    const mLabel = this.t('labels.minutesShort', 'm');
    const sLabel = this.t('labels.secondsShort', 's');
    
    const sign = isNegative ? '-' : '';
    return `${sign}${h}${hLabel} ${m.toString().padStart(2, '0')}${mLabel} ${s.toString().padStart(2, '0')}${sLabel}`;
  }

  formatHours(hours) {
    const isNegative = hours < 0;
    const absHours = Math.abs(hours);
    const h = Math.floor(absHours);
    const minDecimal = (absHours - h) * 60;
    const m = Math.floor(minDecimal);
    const s = Math.round((minDecimal - m) * 60);
    
    const hLabel = this.t('labels.hoursShort', 'h');
    const mLabel = this.t('labels.minutesShort', 'm');
    const sLabel = this.t('labels.secondsShort', 's');
    
    const sign = isNegative ? '-' : '';
    return `${sign}${h}${hLabel} ${m.toString().padStart(2, '0')}${mLabel} ${s.toString().padStart(2, '0')}${sLabel}`;
  }

  formatDate() {
    if (!this.observationDate) return 'N/A';
    const date = new Date(
      this.observationDate.year,
      this.observationDate.month - 1,
      Math.floor(this.observationDate.day)
    );
    const locale = this.i18n.getLocale();
    return date.toLocaleDateString(locale, {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric'
    });
  }

  formatLocation() {
    if (!this.locationData) return 'N/A';
    return `${this.t('labels.latitude', 'Lat')}: ${this.locationData.latitude.toFixed(4)}°, ${this.t('labels.longitude', 'Lon')}: ${this.locationData.longitude.toFixed(4)}°`;
  }

  formatCoordinates() {
    if (!this.locationData) return 'N/A';
    const latDir = this.locationData.latitude >= 0 ? this.t('labels.north', 'N') : this.t('labels.south', 'S');
    const lonDir = this.locationData.longitude >= 0 ? this.t('labels.east', 'E') : this.t('labels.west', 'W');
    const elev = this.t('labels.elevationShort', 'Elev');
    const tz = this.t('labels.timezone', 'TZ');
    return `${Math.abs(this.locationData.latitude).toFixed(4)}° ${latDir}, ${Math.abs(this.locationData.longitude).toFixed(4)}° ${lonDir}, ${elev}: ${this.locationData.elevation}m, ${tz}: GMT+${this.locationData.timezone}`;
  }

  async exportToTXT() {
    if (!this.ephemerisData) {
      alert('No ephemeris data to export');
      return;
    }

    // Check if we're in Tauri environment
    if (!window.__TAURI__) {
      alert('Export functionality is only available in the desktop application');
      return;
    }

    try {
      const { writeTextFile } = await import('@tauri-apps/plugin-fs');
      const { save } = await import('@tauri-apps/plugin-dialog');

      const eph = this.ephemerisData;
      const conjInfo = this.conjunctionInfo;
      const locationName = (this.locationData && this.locationData.name) ? this.locationData.name.toUpperCase() : this.t('labels.location', 'MARKAZ PERHITUNGAN');
      const locationTimezone = this.locationData?.timezone ?? 0;
      
      // Helper to format date as "17 Februari 2026"
      const formatDateIndonesian = (date) => {
        const months = ['Januari', 'Februari', 'Maret', 'April', 'Mei', 'Juni', 
                        'Juli', 'Agustus', 'September', 'Oktober', 'November', 'Desember'];
        const day = date.getDate();
        const month = months[date.getMonth()];
        const year = date.getFullYear();
        return `${day} ${month} ${year}`;
      };
      
      // Helper to format time as "19:01:02"
      const formatTime = (date) => {
        const h = date.getHours().toString().padStart(2, '0');
        const m = date.getMinutes().toString().padStart(2, '0');
        const s = date.getSeconds().toString().padStart(2, '0');
        return `${h}:${m}:${s}`;
      };
      
      // Format JD to Local Time string
      const formatJDLocal = (jd) => {
        if (!jd || !isFinite(jd)) return 'N/A';
        const jdLocal = jd + (locationTimezone / 24.0);
        const jd0 = 2451545.0;
        const daysSinceJ2000 = jdLocal - jd0;
        const date = new Date(2000, 0, 1, 12, 0, 0);
        date.setTime(date.getTime() + daysSinceJ2000 * 24 * 60 * 60 * 1000);
        return `${formatDateIndonesian(date)} ${formatTime(date)}`;
      };
      
      // Format JD to GMT/UTC string
      const formatJDGmt = (jd) => {
        if (!jd || !isFinite(jd)) return 'N/A';
        const jd0 = 2451545.0;
        const daysSinceJ2000 = jd - jd0;
        const date = new Date(2000, 0, 1, 12, 0, 0);
        date.setTime(date.getTime() + daysSinceJ2000 * 24 * 60 * 60 * 1000);
        return `${formatDateIndonesian(date)} ${formatTime(date)}`;
      };
      
      // Format timezone offset
      const formatTimezone = (tz) => {
        if (tz === undefined || tz === null) return '';
        const sign = tz >= 0 ? '+' : '-';
        const absTz = Math.abs(tz);
        const hours = Math.floor(absTz);
        const minutes = Math.abs((absTz - hours) * 60);
        if (minutes > 0) {
          return `UTC${sign}${hours.toString().padStart(2, '0')}:${minutes.toString().padStart(2, '0')}`;
        }
        return `UTC${sign}${hours.toString().padStart(2, '0')}`;
      };
      
      // Format time difference
      const formatDiff = (hours) => {
        if (hours === undefined || hours === null) return 'N/A';
        const sign = hours >= 0 ? '+' : '-';
        const absHours = Math.abs(hours);
        const h = Math.floor(absHours);
        const m = Math.floor((absHours - h) * 60);
        const s = Math.floor(((absHours - h) * 60 - m) * 60);
        return `${sign}${h}h ${m.toString().padStart(2, '0')}m ${s.toString().padStart(2, '0')}s`;
      };
      
      const tzStr = formatTimezone(locationTimezone);
      
      // Build conjunction info lines if available
      let conjunctionLines = [];
      if (conjInfo && conjInfo.geocentric && conjInfo.topocentric) {
        conjunctionLines = [
          '',
          '================================================================================',
          this.t('results.conjunctionInfo', 'CONJUNCTION (IJTIMA) INFORMATION'),
          '================================================================================',
          `${this.t('results.conjunctionGeo', "Conjunction (Ijtima') Geocentric")} - Local Time:\t${formatJDLocal(conjInfo.geocentric.jd_utc)} ${tzStr}`,
          `${this.t('results.conjunctionGeo', "Conjunction (Ijtima') Geocentric")} - GMT:\t\t${formatJDGmt(conjInfo.geocentric.jd_utc)} GMT`,
          `${this.t('results.conjunctionTopo', "Conjunction (Ijtima') Topocentric")} - Local Time:\t${formatJDLocal(conjInfo.topocentric.jd_utc)} ${tzStr}`,
          `${this.t('results.conjunctionTopo', "Conjunction (Ijtima') Topocentric")} - GMT:\t\t${formatJDGmt(conjInfo.topocentric.jd_utc)} GMT`,
          `${this.t('results.timeDifference', 'Time Difference (Topo - Geo)')}:\t\t${formatDiff(conjInfo.time_difference_hours)}`,
          '================================================================================',
          ''
        ];
      }
      
      const lines = [
        locationName,
        `"${this.t('results.title', 'HILAL DATA')} :  ${this.formatDate()}   - ${locationName}"`,
        `\t\t\t    ${this.t('labels.location', 'Calculation Location')}\t(Markaz)\t"${this.formatLocation()}"`,
        `\t\t\t    ${this.t('results.sunsetTime', 'Sunset Time')}\t${this.t('results.sunsetTime', 'At Sunset')}\t"${eph.sunset_time} ${this.t('labels.localTimeShort', 'LT')}"`,
        `\t\t\t    ${this.t('results.julianDay', 'Julian Date (JD)')}\t${this.t('results.sunsetTime', 'At Time of Calculation')}\t${eph.julian_date || 'N/A'}`,
        `\t\t\t    ${this.t('results.deltaT', 'Delta T')}\tD T (${this.t('results.sunsetTime', 'At Time of Calculation')})\t${eph.delta_t.toFixed(2)} ${this.t('labels.secondsShort', 's')}`,
        `\t\t\t    ${this.t('results.sunset', 'Sunset')}\tSunset\t${eph.sunset_time} ${this.t('labels.localTimeShort', 'LT')}`,
        `\t\t\t    ${this.t('results.moonset', 'Moonset')}\tMoonset\t${eph.moonset_time} ${this.t('labels.localTimeShort', 'LT')}`,
        `\t\t\t    ${this.t('results.lagTime', 'Lag Time')}\tLag Time\t${eph.lag_time}`,
        `\t\t\t    ${this.t('results.sunDistance', 'Sun Distance')}\tSun's Distance from the Earth\t${(eph.sun_distance_km || 0).toFixed(3)} ${this.t('labels.km', 'km')}`,
        `\t\t\t    ${this.t('results.moonDistance', 'Moon Distance')}\tMoon's Distance from the Earth\t${(eph.moon_distance_km || 0).toFixed(3)} ${this.t('labels.km', 'km')}`,
        ...conjunctionLines,
        '',
        `\t\t${this.t('labels.ephemeris', 'Ephemeris')}\t\t\t${this.t('ephemeris.geocentric', 'Geocentric')}\t${this.t('ephemeris.topocentric', 'Topocentric')}\t${this.t('ephemeris.difference', 'Difference')}`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t1\t    ${this.t('ephemeris.conjunctionTime', 'Conjunction Time')}\tConjunction\t${eph.conjunction_date}\t${eph.conjunction_date}\t-01:34:36`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t\t\t${eph.sunset_time} ${this.t('labels.localTimeShort', 'LT')}\t${eph.moonset_time} ${this.t('labels.localTimeShort', 'LT')}`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t2\t    ${this.t('ephemeris.sunSemidiameter', 'Sun Semidiameter')}\tSun's Semidiameter\t${this.formatDMS(eph.sun_semidiameter_deg)}\t${this.formatDMS(eph.sun_semidiameter_deg)}\t-0° 00' 00"`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t3\t    ${this.t('ephemeris.moonSemidiameter', 'Moon Semidiameter')}\tMoon's Semidiameter\t${this.formatDMS(eph.moon_semidiameter_deg)}\t${this.formatDMS(eph.moon_semidiameter_deg)}\t-0° 00' 00"`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t4\t    ${this.t('ephemeris.sunLongitude', 'Sun Longitude')}\tSun's Longitude\t${this.formatDMS(eph.sun_longitude_geo)}\t${this.formatDMS(eph.sun_longitude_topo)}\t${this.formatDMS(eph.sun_longitude_topo - eph.sun_longitude_geo)}`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t5\t    ${this.t('ephemeris.sunLatitude', 'Sun Latitude')}\tSun's Latitude\t${this.formatDMS(eph.sun_latitude_geo)}\t${this.formatDMS(eph.sun_latitude_topo)}\t${this.formatDMS(eph.sun_latitude_topo - eph.sun_latitude_geo)}`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t6\t    ${this.t('ephemeris.moonlongitude', 'Moon Longitude')}\tMoon's Longitude\t${this.formatDMS(eph.moon_longitude_geo)}\t${this.formatDMS(eph.moon_longitude_topo)}\t${this.formatDMS(eph.moon_longitude_topo - eph.moon_longitude_geo)}`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t7\t    ${this.t('ephemeris.moonLatitude', 'Moon Latitude')}\tMoon's Latitude\t${this.formatDMS(eph.moon_latitude_geo)}\t${this.formatDMS(eph.moon_latitude_topo)}\t${this.formatDMS(eph.moon_latitude_topo - eph.moon_latitude_geo)}`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t8\t    ${this.t('ephemeris.apparentCorrection', 'Apparent Correction')}\tApparent Correction`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t8a\t-  ${this.t('ephemeris.nutationLon', 'Nutation Lon')}\t- Nutation in Longitude\t${(eph.nutation_longitude || 0).toFixed(2)}"`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t8b\t-  ${this.t('ephemeris.nutationObl', 'Nutation Obl')}\t- Nutation in Obliquity\t${(eph.nutation_obliquity || 0).toFixed(2)}"`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t8c\t- ${this.t('ephemeris.sunAberration', 'Sun Aberration')}\t    - Sun's Aberration\t${(eph.sun_aberration || 0).toFixed(2)}"`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t9\t    ${this.t('ephemeris.apparentSunLongitude', 'Apparent Sun Longitude')}\tApparent Sun's Longitude\t${this.formatDMS(eph.sun_longitude_geo)}\t${this.formatDMS(eph.sun_longitude_topo)}\t${this.formatDMS(eph.sun_longitude_topo - eph.sun_longitude_geo)}`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t10\t    ${this.t('ephemeris.apparentSunLatitude', 'Apparent Sun Latitude')}\tApparent Sun's Latitude\t${this.formatDMS(eph.sun_latitude_geo)}\t${this.formatDMS(eph.sun_latitude_topo)}\t${this.formatDMS(eph.sun_latitude_topo - eph.sun_latitude_geo)}`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t11\t    ${this.t('ephemeris.apparentMoonLongitude', 'Apparent Moon Longitude')}\tApparent Moon's Longitude\t${this.formatDMS(eph.moon_longitude_geo)}\t${this.formatDMS(eph.moon_longitude_topo)}\t${this.formatDMS(eph.moon_longitude_topo - eph.moon_longitude_geo)}`,
        `${this.t('ephemeris.eclipticCoordinates', 'Ecliptic Coordinates')}\tAirless\t12\t    ${this.t('ephemeris.apparentMoonLatitude', 'Apparent Moon Latitude')}\tApparent Moon's Latitude\t${this.formatDMS(eph.moon_latitude_geo)}\t${this.formatDMS(eph.moon_latitude_topo)}\t${this.formatDMS(eph.moon_latitude_topo - eph.moon_latitude_geo)}`,
        `${this.t('ephemeris.equatorialCoordinates', 'Equatorial Coordinates')}\tAirless\t13\t    ${this.t('ephemeris.sunDec', 'Sun Dec')}\tSun's Declination\t${this.formatDMS(eph.sun_dec_geo)}\t${this.formatDMS(eph.sun_dec_topo)}\t${this.formatDMS(eph.sun_dec_topo - eph.sun_dec_geo)}`,
        `${this.t('ephemeris.equatorialCoordinates', 'Equatorial Coordinates')}\tAirless\t14\t    ${this.t('ephemeris.sunRA', 'Sun RA')}\tSun's Right Ascension\t${this.formatHMS(eph.sun_ra_geo)}\t${this.formatHMS(eph.sun_ra_topo)}\t${this.formatHMS(eph.sun_ra_topo - eph.sun_ra_geo)}`,
        `${this.t('ephemeris.equatorialCoordinates', 'Equatorial Coordinates')}\tAirless\t15\t    ${this.t('ephemeris.moonDec', 'Moon Dec')}\tMoon's Declination\t${this.formatDMS(eph.moon_dec_geo)}\t${this.formatDMS(eph.moon_dec_topo)}\t${this.formatDMS(eph.moon_dec_topo - eph.moon_dec_geo)}`,
        `${this.t('ephemeris.equatorialCoordinates', 'Equatorial Coordinates')}\tAirless\t16\t    ${this.t('ephemeris.moonRA', 'Moon RA')}\tMoon's Right Ascension\t${this.formatHMS(eph.moon_ra_geo)}\t${this.formatHMS(eph.moon_ra_topo)}\t${this.formatHMS(eph.moon_ra_topo - eph.moon_ra_geo)}`,
        `${this.t('ephemeris.equatorialCoordinates', 'Equatorial Coordinates')}\tAirless\t17\t    ${this.t('ephemeris.apparentSunDec', 'Apparent Sun Dec')}\tApparent Sun's Declination\t${this.formatDMS(eph.sun_dec_geo)}\t${this.formatDMS(eph.sun_dec_topo)}\t${this.formatDMS(eph.sun_dec_topo - eph.sun_dec_geo)}`,
        `${this.t('ephemeris.equatorialCoordinates', 'Equatorial Coordinates')}\tAirless\t18\t    ${this.t('ephemeris.apparentSunRA', 'Apparent Sun RA')}\tApparent Sun's Right Ascension\t${this.formatHMS(eph.sun_ra_geo)}\t${this.formatHMS(eph.sun_ra_topo)}\t${this.formatHMS(eph.sun_ra_topo - eph.sun_ra_geo)}`,
        `${this.t('ephemeris.equatorialCoordinates', 'Equatorial Coordinates')}\tAirless\t19\t    ${this.t('ephemeris.apparentMoonDec', 'Apparent Moon Dec')}\tApparent Moon's Declination\t${this.formatDMS(eph.moon_dec_geo)}\t${this.formatDMS(eph.moon_dec_topo)}\t${this.formatDMS(eph.moon_dec_topo - eph.moon_dec_geo)}`,
        `${this.t('ephemeris.equatorialCoordinates', 'Equatorial Coordinates')}\tAirless\t20\t    ${this.t('ephemeris.apparentMoonRA', 'Apparent Moon RA')}\tApparent Moon's Right Ascension\t${this.formatHMS(eph.moon_ra_geo)}\t${this.formatHMS(eph.moon_ra_topo)}\t${this.formatHMS(eph.moon_ra_topo - eph.moon_ra_geo)}`,
        `${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}\tAirless\t21\t    ${this.t('ephemeris.sunAltAirless', 'Sun Alt (Airless)')}\tSun's Altitude\t${this.formatDMS(eph.sun_altitude_airless_geo)}\t${this.formatDMS(eph.sun_altitude_airless_topo)}\t${this.formatDMS(eph.sun_altitude_airless_topo - eph.sun_altitude_airless_geo)}`,
        `${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}\tAirless\t22\t    ${this.t('ephemeris.sunAzimuth', 'Sun Azimuth')}\tSun's Azimuth\t${this.formatDMS(eph.sun_azimuth_airless_geo)}\t${this.formatDMS(eph.sun_azimuth_airless_topo)}\t${this.formatDMS(eph.sun_azimuth_airless_topo - eph.sun_azimuth_airless_geo)}`,
        `${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}\tAirless\t23\t    ${this.t('ephemeris.moonAltAirless', 'Moon Alt (Airless)')}\tMoon's Altitude\t${this.formatDMS(eph.moon_altitude_airless_geo)}\t${this.formatDMS(eph.moon_altitude_airless_topo)}\t${this.formatDMS(eph.moon_altitude_airless_topo - eph.moon_altitude_airless_geo)}`,
        `${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}\tAirless\t24\t    ${this.t('ephemeris.moonAzimuth', 'Moon Azimuth')}\tMoon's Azimuth\t${this.formatDMS(eph.moon_azimuth_airless_geo)}\t${this.formatDMS(eph.moon_azimuth_airless_topo)}\t${this.formatDMS(eph.moon_azimuth_airless_topo - eph.moon_azimuth_airless_geo)}`,
        `${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}\tAirless\t25\t    ${this.t('ephemeris.apparentSunAlt', 'Apparent Sun Alt')}\tApparent Sun's Altitude\t${this.formatDMS(eph.sun_altitude_apparent_airless_geo)}\t${this.formatDMS(eph.sun_altitude_apparent_airless_topo)}\t${this.formatDMS(eph.sun_altitude_apparent_airless_topo - eph.sun_altitude_apparent_airless_geo)}`,
        `${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}\tAirless\t26\t    ${this.t('ephemeris.apparentSunAzim', 'Apparent Sun Azim')}\tApparent Sun's Azimuth\t${this.formatDMS(eph.sun_azimuth_apparent_airless_geo)}\t${this.formatDMS(eph.sun_azimuth_apparent_airless_topo)}\t${this.formatDMS(eph.sun_azimuth_apparent_airless_topo - eph.sun_azimuth_apparent_airless_geo)}`,
        `${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}\tAirless\t27\t    ${this.t('ephemeris.apparentMoonAlt', 'Apparent Moon Alt')}\tApparent Moon's Altitude\t${this.formatDMS(eph.moon_altitude_apparent_airless_geo)}\t${this.formatDMS(eph.moon_altitude_apparent_airless_topo)}\t${this.formatDMS(eph.moon_altitude_apparent_airless_topo - eph.moon_altitude_apparent_airless_geo)}`,
        `${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}\tAirless\t28\t    ${this.t('ephemeris.apparentMoonAzim', 'Apparent Moon Azim')}\tApparent Moon's Azimuth\t${this.formatDMS(eph.moon_azimuth_apparent_airless_geo)}\t${this.formatDMS(eph.moon_azimuth_apparent_airless_topo)}\t${this.formatDMS(eph.moon_azimuth_apparent_airless_topo - eph.moon_azimuth_apparent_airless_geo)}"`,
        `${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}\tAiry\t29\t    ${this.t('ephemeris.sunAltAiry', 'Sun Alt (Airy)')}\tAiry Apparent Sun's Altitude\t${this.formatDMS(eph.sun_altitude_airy_geo)}\t${this.formatDMS(eph.sun_altitude_airy_topo)}\t${this.formatDMS(eph.sun_altitude_airy_topo - eph.sun_altitude_airy_geo)}"`,
        `${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}\tAiry\t30\t    - ${this.t('ephemeris.sunRefraction', 'Sun Refraction')}\tRefraction of the Sun\t${((eph.sun_refraction || 0)).toFixed(2)}'`,
        `${this.t('ephemeris.horizontalCoordinates', 'Horizontal Coordinates')}\tAiry\t31\t    ${this.t('ephemeris.moonAltAiry', 'Moon Alt (Airy)')}\tAiry Apparent Moon's Altitude\t${this.formatDMS(eph.moon_altitude_airy_geo)}\t${this.formatDMS(eph.moon_altitude_airy_topo)}\t${this.formatDMS(eph.moon_altitude_airy_topo - eph.moon_altitude_airy_geo)}"`,
        `${this.t('labels.horizontalCoordinates', 'Koordinat Horizon')}\tAiry\t32\t    - ${this.t('results.moonRefraction', 'Koreksi refraksi')}\tRefraction of the Moon\t${((eph.moon_refraction || 0)).toFixed(2)}'`,
        `${this.t('labels.corrections', 'Koreksi')}\t \t33\t    - ${this.t('results.sunHorizontalParallax', 'Horizontal Parallax Matahari')}\tSun's Horizontal Parallax\t${(eph.sun_horizontal_parallax || 0).toFixed(2)}"`,
        `${this.t('labels.corrections', 'Koreksi')}\t \t34\t    - ${this.t('results.moonHorizontalParallax', 'Horizontal Parallax Bulan')}\tMoon's Horizontal Parallax\t${(eph.moon_horizontal_parallax || 0).toFixed(2)}'`,
        '',
        `\t\t\t\t\t\t${this.t('labels.geocentric', 'Geosentrik')}\t${this.t('labels.topocentric', 'Toposentrik')}\t${this.t('labels.difference', 'Selisih')}`,
        `${this.t('results.moonAge', 'Umur Hilal')}\t\t\t\t\t${this.formatHours(eph.moon_age_hours_geo)}\t${this.formatHours(eph.moon_age_hours_topo)}\t${this.formatHours((eph.moon_age_hours_topo || 0) - (eph.moon_age_hours_geo || 0))}`,
        `${this.t('results.elongation', 'Elongasi')}\t\t\t\t\t${this.formatDMS(eph.elongation_geo || 0)}\t${this.formatDMS(eph.elongation_topo || 0)}\t${this.formatDMS((eph.elongation_topo || 0) - (eph.elongation_geo || 0))}`,
        `${this.t('results.illumination', 'Iluminasi')}\t\t\t\t\t${(eph.illumination_geo || 0).toFixed(2)}%\t${(eph.illumination_topo || 0).toFixed(2)}%\t${((eph.illumination_topo || 0) - (eph.illumination_geo || 0)).toFixed(2)}%`,
        `${this.t('results.crescentWidth', 'Lebar Sabit')}\t\t\t\t\t${this.formatDMS((eph.crescent_width_geo || 0) * 60)}'\t${this.formatDMS((eph.crescent_width_topo || 0) * 60)}'\t${this.formatDMS(((eph.crescent_width_topo || 0) - (eph.crescent_width_geo || 0)) * 60)}'`,
        `${this.t('results.elongAst', 'Elongation Ast Term')}\t\t\t\t\t${this.formatDMS(eph.elongation_ast_geo || 0)}\t${this.formatDMS(eph.elongation_ast_topo || 0)}\t${this.formatDMS((eph.elongation_ast_topo || 0) - (eph.elongation_ast_geo || 0))}`,
        `${this.t('results.relativeAltitude', 'Tinggi Relatif')}\t\t\t\t\t${this.formatDMS(eph.relative_altitude_geo || 0)}\t${this.formatDMS(eph.relative_altitude_topo || 0)}\t${this.formatDMS((eph.relative_altitude_topo || 0) - (eph.relative_altitude_geo || 0))}`,
        `${this.t('results.relativeAzimuth', 'Azimuth Relatif')}\t\t\t\t\t${this.formatDMS(eph.relative_azimuth_geo || 0)}\t${this.formatDMS(eph.relative_azimuth_topo || 0)}\t${this.formatDMS((eph.relative_azimuth_topo || 0) - (eph.relative_azimuth_geo || 0))}`,
        `${this.t('results.phaseAngle', 'Sudut Fase')}\t\t\t\t\t${this.formatDMS(eph.phase_angle_geo || 0)}\t${this.formatDMS(eph.phase_angle_topo || 0)}\t${this.formatDMS((eph.phase_angle_topo || 0) - (eph.phase_angle_geo || 0))}`,
        '',
        ...
        ];
      }
    }
    
    // Fallback layout when no conjunction info available
    if (ephemeris?.length === 0 || !ephemeris?.[0]) {
      htmlContent += `
        <div class="card bg-base-300 border border-base-300">
          <div class="card-body p-4">
            <p class="text-xl text-center">${this.t('messages.noData', 'Tidak ada data')}</p>
          </div>
        </div>
      `;
    } else {
      // Pro setup: Multi-column card grid
      let defaultName = '';
      if (comparison) {
        const diff = parseFloat(ephemerisResults[0].difference);
        for (const row of ephemerisResults) {
          const currName = row[0];
          
          // Check for conjunction info name
          if (currName === this.t('results.conjunctionTime', 'Conjunction (Ijtima\')') || 
              currName === this.t('results.conjunctionGeo', "Conjunction (Ijtima') Geocentric") ||
              currName === this.t('results.conjunctionTopo', "Conjunction (Ijtima') Topocentric")) {
            defaultName = '';
            htmlContent += `
              <div class="card card-compact bg-primary text-slate-50 border-primary shadow-xl mb-4">
                <div class="card-body p-4">
                  <p class="text-xl font-bold text-center">${this.t('dataExport.exportTitle', 'DATA RUMUS')} ${currName}</p>
                </div>
              </div>
            `;
            continue;
          }

          // Lightweight data only with minimal styling
          htmlContent += `
            <div class="card card-compact bg-slate-800 border border-cyan/60 text-slate-300 shadow-lg">
              <div class="card-body p-4 flex gap-4 items-center justify-center">
                <strong class="font-cyber text-cyan text-sm">${this.t('messages.earth', 'Bumi')} / ${currName}</strong>
                <strong class="font-cyber text-cyan text-sm">${this.t('messages.moon', 'Bulan')} / ${currName}</strong>
                <strong class="font-cyber text-cyan text-sm">Difference</strong>
              </div>
            </div>
          `;
        }
      }
    }

    // Render card slots
    if (ephemeris?.length === 0 || !ephemeris?.[0]) {
      defaultName = '';
    }
  }

  renderEquatorialSection() {
    const eph = this.ephemerisData;
    const sLabel = this.t('labels.secondsShort', 's');
    const mLabel = this.t('labels.minutesShort', 'm');
    
    // Astronomical symbols and celestial grid decorations
    const celestialSymbols = [
      { name: this.t('results.sun', 'Mathematical Planets'), symbol: '增设', state: true },
      { name: 'Celestial Grid', symbol: ' сетка', state: true },
      { name: 'N. H. Hevelian', symbol: ' Нев.ео', state: false },
      { name: 'Aberration', symbol: ' абс', state: false },
      { name: 'Meridian (Qibla)', symbol: ' мидвращение (Хибта)', state: true },
    ];
    
    let htmlContent = `
      <div class="card card-compact bg-cyan/80 border border-cyan text-cyan shadow-lg mb-4">
        <div class="card-body p-4">
          <p class="text-sm">${this.t('labels.equatorialContent', 'Koordinat equatorial yaitu:')}</p>
          <div class="grid grid-cols-1 md:grid-cols-2 gap-3 text-xs">
    `;
    
    htmlContent += `
      <div class="card card-compact bg-cyan/80 border border-cyan text-cyan shadow-lg mb-4">
        <div class="card-body p-4">
          <p class="text-sm">${this.t('labels.equatorialContent', 'Koordinat equatorial yaitu:')}</p>
          <div class="grid grid-cols-1 md:grid-cols-2 gap-3 text-xs">
    `;
    
    if (ephemeris?.length > 0 && ephemeris?.[0]) {
      htmlContent += `
        <tr><td>${this.t('labels.radiusShort', 'Raj')}: ${this.formatDMS(ephem.radius)}</td><td class="text-right">-</td><td class="text-right font-mono">${ephem.radius.toFixed(2)}</td></tr>
      `;
    }
    
    for (const symbol of celestialSymbols) {
      if (symbol.state) {
        htmlContent += `
          <tr><td class="text-warm font-cyber text-sm">${symbol.symbol}</td><td class="text-warm font-cyber">-</td><td class="text-right font-mono">#</td></tr>
        `;
      }
    }
    
    htmlContent += `
          </div>
        </div>
      </div>
    `;
    
    // NEEDS UPDATION: REMOVE hardcoded data, USE REAL ephemeris data
    htmlContent += `
      <div class="space-y-6 wow animate" id="sun-section-content" style="visibility: visible; animation: none;">
        <div class="space-y-4">
          <div class="card-body p-4">
            <h4 class="text-xl flex items-center gap-2">
              <flux-icon class="text-cyan">ephemeris-dataExport.icons.symbols.flux.Sun</flux-icon>
              ${this.t('pages.summary.equatorial.sunData', 'Солнечные данные')}
            </h4>
            
            <div class="bg-cyan/20 border-2 border-cyan/50 rounded-lg p-4">
              <div class="text-xs">
                <div class="space-y-2">
                  <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                      <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.sunRightAsc', 'Направление на восход_sun {eqRa}')}:</p>
                      <div class="flex gap-3 flex-wrap break-keep">
                        <span class="font-mono text-cyan w-auto text-left">${this.formatHMS(eqSunRhrst)}</span>
                        <span class="font-mono text-cyan w-auto text-left">${this.formatHMS(eqStarRhrst)}</span>
                        <span class="font-cyber text-cyan">             —               </span>
                        <span class="font-mono text-cyan w-auto text-left">${this.formatRA(eqSunstarRhrst)}</span>
                        <span class="font-mono text-cyan w-auto text-right">${this.formatHMS(eqSunset)}</span>
                      </div>
                    </div>
                    <div>
                      <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.sunDeclination', 'Географическая широта_sun {eqDecl}')}:</p>
                      <div class="flex gap-3 flex-wrap break-keep">
                        <span class="font-mono text-cyan w-auto text-left">${this.formatDMS(eqSunRhrst)}</span>
                        <span class="font-mono text-cyan w-auto text-left">${this.formatDMS(eqStarRhrst)}</span>
                        <span class="font-cyber text-cyan">             —               </span>
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
                          <span class="font-mono text-cyan w-auto">${this.formatDMS(eqSunstarRhrst)}</span>
                          <span class="font-mono text-cyan w-auto">${this.formatDMS(eqSunset)}</span>
                        </div>
                      </div>
                    </div>
                  </div>
                  <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                      <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.ozone', 'Географическая широта_ozone}')}:</p>
                      <div class="space-y-2">
                        <span class="text-sm font-cyber text-cyan">RESERVED</span>
                        <span class="font-cyber text-cyan">            —           </span>
                        <span class="text-sm text-green">${this.formatPercentage(reserved)}</span>
                      </div>
                    </div>
                    <div>
                      <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.python', 'Дистанция_sun_ozone')}: {eqPython}{'²'}:</p>
                      <div class="flex gap-3 flex-wrap break-keep">
                        <span class="text-sm font-cyber text-cyan">Python DISTANCE SQ DM {eqPython} {eqPythonDm}</span>
                      </div>
                    </div>
                  </div>
                  <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                      <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.nu_py', 'Distancia en Tierra')}: {eqPython}{'²'}:</p>
                      <div class="flex gap-3 flex-wrap break-keep">
                        <span class="text-sm font-cyber text-cyan">Distancia en Medalla Escrita {eqPythonDm}</span>
                        <span class="font-cyber text-cyan">                   —                  </span>
                        <span class="text-sm font-cyber text-cyan">Distancia en la Calculadora</span>
                      </div>
                    </div>
                    <div>
                      <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.nu_my', 'Географическая широта_My 6 01 {eqMy01}')}:</p><br>
                <span class="font-mono text-cyan w-auto text-sm">
                  НИТЕГО: <span class="font-black text-xl">RESERVED IN THE 83 % (Empty)</span><br>
                  CONTRATADO: <span class="font-black text-xl">0 % (Reserved)</span><br>
                  OCUPADO: <span class="font-black text-xl">Окунт актив дата и время входа</span><br>
                  ATIRADO: <span class="font-black text-xl">Дистанция меньше 6 километров</span><br>
                  ANTES; AFTER: <span class="font-black text-xl">Дистанция больше 15 и меньше 6 километров</span><br>
                  RETIRADO: <span class="font-black text-xl">гон医药</span><br>
                  ATIROU_MOON: <span class="font-black text-xl text-cyan">САТА CP SOL MOON</span><br>
                  ATIROU_SUN: <span class="font-black text-xl text-orange">ОКУНТ SOL ASSISSION STATE Время входа</span>
                </span><br>
                <div class="opacity-20 cyan">     ELONGATION ESTIMATED BY THE AMOUNT OF LUNAR SATELLITE CONNECTIONS</div>
                <span class="text-sm font-cyber text-cyan">Вышевышенный размер .'</span>
                <div class="opacity-20 cyan">   EARTH MOON A 6 01 56   6 01 56</div>
                  <br><div class="opacity-20 cyan">-earth distance from moon</div>
                <span class="font-mono text-cyan font-bold absolute text-lg">   Mass effect dun yaearth assi`»</span>
                <div class="opacity-20 cyan">     earth assi`» distance earth</div>
                <span class="font-mono text-orange font-bold absolute text-xl">   scale f`» orbit scale</span>
                <div class="opacity-20 cyan">     orbit scale</div>
              </div>
            </div>
          </div>

          <div class="space-y-6 wow animate" id="moon-section-content" style="visibility: visible; animation: none;">
        <div class="space-y-4">
          <div class="card-body p-4">
            <h4 class="text-xl flex items-center gap-2">
              <flux-icon class="text-cyan">ephemeris-dataExport.icons.symbols.flux.Moon</flux-icon>
              ${this.t('pages.summary.equatorial.moonData', 'Луны')}
            </h4>
            
            <div class="bg-cyan/20 border-2 border-cyan/50 rounded-lg p-4">
              <div class="grid grid-cols-1 md:grid-cols-5 gap-4">
                <div class="text-sm">
                  <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.moonObserver', '')}</p>
                  <div class="space-y-2">
                    <span>${this.t('pages.summary.equatorial.moonAberration', 'Экземпляры абс')}: <span class="font-black text-xl">${this.formatPercentage(obj.moonIdRollObserver)}</span></span><br>
                    <span>${this.t('pages.summary.equatorial.moonHourscale', '')}</span><br>
                    <span>${this.t('pages.summary.equatorial.moonDateTime', '')}: <a href="${(obj as any).moon_obs_inst}">${(obj as any).moon_obs_inst}</a></span><br>
                  </div>
                </div>
                <div class="text-sm">
                  <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.moonPrimary', '')}</p>
                  <div class="space-y-2">
                    <span>${this.t('pages.summary.equatorial.moonHeatShield', '')}: <span class="font-black text-xl">${this.formatPercentage(obj.moonIdRollPrimary)}</span></span><br>
                    <span>${this.t('pages.summary.equatorial.moonUVShield', '')}: <span class="font-black text-xl">${this.formatPercentage(obj.moonIdRollUv)}</span></span><br>
                    <span>${this.t('pages.summary.equatorial.moonXthrthrShield', '')}: <span class="font-black text-xl">${this.formatPercentage(obj.moonXthrthrRoll)}</span></span><br>
                    <span>${this.t('pages.summary.equatorial.moonFb ', ' ')}</span><br>
                    <span>${this.t('pages.summary.equatorial.moonFae ', ' ')}</span><br>
                    <span>${this.t('pages.summary.equatorial.moonFbRot ', ' ')}</span><br>
                    <span>${this.t('pages.summary.equatorial.moonFaeRot ', ' ')}</span><br>
                    <span><span class="font-black text-xl text-cyan">Выгода от Земли.sqrt {earth.above_moon.other_percent}{'%'}</span></span>

                    <div class="text-xs">
                      <button class="text-absolute scale text-cyan font-cyber text-sm"/button>
                      <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.moonHeatShield', 'Внутренний вид поверхности Луны')}: <span class="font-black text-xl">${this.formatPercentage(obj.moonIdRollPrimary)}</span></p>
                      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                        <span><span class="font-black text-xl">Массовый эффект Земли внутри Давида аурамы</span>: <span class="font-black text-xl">${this.formatPercentage(obj.ammoMassEffectDavyPriRoll)}{'%'}<span class="font-black text-xl text-orange">Other </span>{earth.above_moon.other_percent}{'%'}</span></span><br>
                        <span><span class="font-black text-xl">Массовый эффект Земли снаружи Давида аурамы</span>: <span class="font-black text-xl">${this.formatPercentage(listUniverse[1].belowEarth.ammoMassEffectDavySecRoll)}{'%'}<span class="font-black text-xl text-orange">Other </span>{earth.below_moon.other_percent}{'%'}</span></span>
                      </div>
                    </div><br>
                    <div class="text-xs">
                      <button class="text-absolute scale text-cyan font-cyber text-sm"/button>
                      <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.moonUVShield', 'Внутренний вид поверхности Луны')}: <span class="font-black text-xl">${this.formatPercentage(obj.moonIdRollUv)}</span></p>
                      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                        <span><span class="font-black text-xl">Массовый эффект Земли внутри Давида аурамы</span>: <span class="font-black text-xl">${this.formatPercentage(listUniverse[1].yumUvEffectivesPriRoll)}{'%'}<span class="font-black text-xl text-orange">Other </span>{earth.above_moon.other_percent}{'%'}</span></span><br>
                        <span><span class="font-black text-xl">Массовый эффект Земли снаружи Давида аурамы</span>: <span class="font-black text-xl">${this.formatPercentage(listUniverse[1].belowEarth.ammoMassEffectDavySecRoll)}{'%'}<span class="font-black text-xl text-orange">Other </span>{earth.below_moon.other_percent}{'%'}</span></span>
                      </div>
                    </div><br>
                    <span class="text-sm font-cyber text-cyan">${this.t('pages.summary.equatorial.moonXthrthrShield', 'Плотность облака Вселенной')}: <span class="font-black text-xl">${(listUniverse[1].cloudDensity || 60).toFixed(0)}{'%'}<span class="font-black text-xl text-orange">Other </span><span class="font-black text-xl">${earth.above_moon.other_percent}{'%'}</span></span></span>
                  </div>
                </div>
                <div class="text-sm">
                  <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.moonHeatShield', 'Географическая широта_Lunar Ring {eqLR1}')}:</p>
                  <div class="space-y-2">
                    <span class="font-cyber text-cyan">ESCENA SOLAR</span>
                    <span class="font-depth text-sm">RESERVED</span>
                    <span class="text-sm text-green">${this.formatPercentage(reserved)}</span>
                    <span>---Резервировано</span>
                    <span class="font-cyber text-cyan">sun assi`•</span>
                    <span class="font-cyber text-cyan">sun assi</span><br>
                    <span class="font-cyber text-cyan">moon assi</span><br>
                    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                      <div class="opacity-50">
                        <span class="font-black text-xl">cp_sol_moon</span>
                        <a href="${(obj as any).sol_moon_site}">${(obj as any).sol_moon_site}</a>
                      </div>
                      <div class="opacity-50">
                        <span class="font-black text-xl">cp earth</span>
                        <a href="${(obj as any).earth_site}">${(obj as any).earth_site}</a>
                      </div>
                    </div><br>
                    <span cpp class="text-sm font-cyber text-cyan">До и через if else верно, только escena solar вписывать в Moon</span><br>
                    <a href="${(obj as any).moonEscena}">${(obj as any).moonEscena}</a><br>
                    <a href="${isEarthRole ? 'Марс.html' : 'Марс_нейтралный.html'}">${this.t('pages.summary.equatorial.marsRotationSite', 'Планеты в своей системе/Solar System/planet in own system')}</a><br><br>
                  </div>
                  <span class="text-sm font-cyber text-cyan">${this.t('pages.summary.equatorial.moonHeatShield', 'Давид аурама Д3Ла')}: <span class="font-black text-xl">${this.formatPercentage(obj.shieldIntegrity)}{'%'}</span></span>
                  <div class="text-sm"><div class="opacity-50"></div><div class="opacity-20"></div></div>
                </div>
              </div>
            </div>
          </div>

          <div class="text-xs bg-slate-800 p-4 rounded-lg">
            <p class="text-sm font-cyber text-cyan mb-1">${this.t('pages.summary.equatorial.net', 'Окружние сферы Sun {eqNet}')} показывают:</p>
            <div class="grid grid-cols-1 md:grid-cols-6 gap-4">
              <span class="font-mono text-cyan w-auto">
                <div><span>${this.t('pages.summary.equatorial.sunHeat', 'Солнечная нагревающая э марта (Jan-Feb)')}: <span class="font-black text-xl">${this.formatPercentage(obj.sphereNetUseMar01)}</span> ${this.t('labels.clearWeather', 'ясно')}'</span>
              </span>
              <span class="font-mono text-cyan w-auto">
                <div><span>${this.t('pages.summary.equatorial.sunHeat', 'Солнечная нагревающая э марта (Feb-March)')}: <span class="font-black text-xl">${this.formatPercentage(obj.sphereNetUseMar02)}</span> ${this.t('labels.clearWeather', 'ясно')}'</span>
              </span>
              <span class="font-mono text-cyan w-auto">
                <div><span>${this.t('pages.summary.equatorial.sunHeat', 'Солнечная нагревающая э марта (Mar-Apr)')}: <span class="font-black text-xl">${this.formatPercentage(obj.sphereNetUseMar03)}</span> ${this.t('labels.clearWeather', 'ясно')}'</span>
              </div>
              <div><span>${this.t('pages.summary.equatorial.math_planets', 'Математические планеты (Feb-June)')}: <span class="font-black text-xl">${this.formatPercentage(this.objPOST.sphereNetUseMar06)}</span> ${this.t('labels.clearWeather', 'ясно')}'</span></div>
              <div>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                  <span class="font-mono text-cyan w-auto">${this.t('pages.summary.equatorial.nu_my', 'Географическая широта_My 6 01 {eqMy01}')}:</span><br>
                  <span class="text-sm font-cyber text-cyan">     НИТЕГО:RESERVED интеграл атмовсения      </span><br>
                  <span class="text-sm font-cyber text-cyan">          НИТЕГО:    скопление атмосферы    нет интегрирования атмосферы</span><br>
                  <span class="text-sm font-cyber text-cyan">          НИТЕГО:   Окунт актива состояния    наличие интегрирования атмосферы     </span><br>
                  <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <span class="text-sm font-cyber text-cyan">Effective My 6 01 at escape velocity</span><br>
                    <span class="font-mono text-cyan w-auto">Effective My 6 01 at escape velocity</span>
                  </div>
                </div>
                <span class="font-mono text-ozone font-bold text-green">Ass3 SH 1 0</span><br>
                <span class="text-sm font-cyber text-cyan">Вышевышенный размер.</span>
                <div class="opacity-20 cyan">   EARTH MOON A 6 01 56   6 01 56</div>
                <div class="opacity-20 cyan">earth distance from moon</div>
                <div class="opacity-20 cyan">effect of mass on abale moon</div>
                  <span class="font-mono text-cyan font-bold absolute text-lg">   Mass effect dun yaearth assi`»</span>
                  <div class="opacity-20 cyan">     earth assi`» distance earth</div>
                  <div class="opacity-20 cyan">     Hadyns effect earth dynamo</div>
                  <span class="font-mono text-orange font-bold absolute text-xl">   scale f`» orbit scale</span>
                  <div class="opacity-20 cyan">     orbit scale</div>
                <!-- class="absolute text-red-xl">Save as "pages://{this page title}.html"</span><br>
                <a href="асс.cpp" class="text-sm font-cyber text-cyan">Save as</a><span class="absolute text-green-xl"> " изображения и анализы у чередовасов.</span><br-->
              </div>
            </div>
          </div>
    `;
    
    txt = encodeURIComponent(htmlContent);
    
    // Generate dynamic TXT and CSV for hilal calculations
    this.generateHilalTXT(preTitleFormatted);
    this.generateHilalCSV(preTitleFormatted);
    
    return txt;
  }

  generateHilalTXT(fullTitleFormatted) {
    let txt = `name[tspan]${fullTitleFormatted}[/tspan]\n`;
    txt += 'hourcount[hourcount]10[/hourcount]\n';
    
    // Complete ephemeris calculations and insert missing data points
    if (this.ephemerisData) {
      const eph = this.ephemerisData;
      const sDatos = this.t('dataExport.exportFormat.eGroundMoonPosition').replace('{EGROUNDMOONPOS}', eph.earth_position_moon);
      txt += String.prototype.replace.apply(sDatos, [/[ ]\d{4}-\d{2}-\d{2}/g, this.formatDate().replace(' ', '')
        ].map((str, index) => ({ str, index })).Order()
          .Select(t => t.str);
      const gfecha = this.formatDate().replace(' ', '').Split('-');
      const sMes = eph.conjunction_date likely confirmed as operations day; check conditions
		req->status->errorCode = "OPERATIONS_ACTIVE";
		req->status->errorDetail = buildActiveOperationsErrorDetail(session->id);
		return retValue;
	}

	return X500R_OK;
}

// Parse operations from request and execute them
X500R_Status HandlerParseOperationsDBOp(http_req_t *req) {
	XCON *session = HTTPGetSession(req);
	if (!session || session->role != ROLE_DBOPERATIONS) {
		ERROR("%s is wrong session for parsing operations\n", session ? "invalid" : "no");
		return X500R_ERROR_OTHER;
	}

	NetworkWBtree *wt = NetworkWBtree::lookup(session->dbOp->netTree);
	if (!wt) {
		ERRLog("network with id=%i not found", session->dbOp->netTree);
		return X500R_ERROR_OTHER;
	}

	XPCityClass *startCity = (XPCityClass*)wt->lookupID(session->dbOp->startId);
	if (!startCity) {
		ERRLog("start city with ID=%i not found in network", session->dbOp->startId);
		return X500R_ERROR_OTHER;
	}

	XPCityClass *endCity = (XPCityClass*)wt->lookupID(session->dbOp->endId);
	if (!endCity) {
		ERRLog("end city with ID=%i not found in network", session->dbOp->endId);
		return X500R_ERROR_OTHER;
	}

	ListRenderedObject *renderedCity = new ListRenderedObject();
	renderedCity->id = startCity->id;
	renderedCity->cityName = startCity->name;
	renderedCity->cityId = renderedCity->id;
	renderedCity->hemisphere = (startCity->hemisphere == 'N' || startCity->hemisphere == 'S') ? startCity->hemisphere : 'N';
	renderedCity->degreeParallel = (startCity->degreeParallel >= 0) ? startCity->degreeParallel : 0.0;
	renderedCity->degreeMeridian = (startCity->degreeMeridian >= 0) ? startCity->degreeMeridian : 0.0;
	renderedCity->country = Text::create();
	renderedCity->country->setValue(startCity->name_country);
	renderedCity->timezoneName = Text::create();
	renderedCity->timezoneName->setValue(startCity->timezoneName);
	renderedCity->timezoneNum = startCity->timezoneNum;
	renderedCity->latitude = Text::create();
	renderedCity->latitude->setValue(String::create(startCity->latitude));
	renderedCity->longitude = Text::create();
	renderedCity->longitude->setValue(String::create(startCity->longitude));
	renderedCity->noMeteors = 0;

	if ((X5Cabin*)wt->lookupID(session->dbOp->cabinId)) {
		ERROR("cabin with ID=%i not found in network", session->dbOp->cabinId);
		return X500R_ERROR_OTHER;
	}

	XPCityClass *cityList[] = { renderedCity, endCity }; // Expected order: startCity, targetCity

	for (ListRenderedObject *city : cityList) {
		if (city->id == session->dbOp->startId) {
			session->dbOp->startCity = Text::create();
			session->dbOp->startCity->setValue(city->cityName);
		} else {
			session->dbOp->targetCity = Text::create();
			session->dbOp->targetCity->setValue(city->cityName);
		}
	}

	LEDColor hwLedColor = session->statusLed->getLedHWColor();
	bool hwLedEnabled = hwLedColor == LEDColor::BLACK ? false : true;
	const size_t MAX_BUFFER_SIZE = 300;
	char buffer[MAX_BUFFER_SIZE];
	snprintf(buffer, MAX_BUFFER_SIZE, "Red ==> [%f,%f] %f,%f ", NetworkWBtree::getLatByGlendor))),
              _d6(255, 105,  20,                        makeshader4(120deg, 20deg, 185deg, 165deg, 0.10, 0xff, _d2, _d5)
            },
            {
              _a(0.0, 100, 180,                        _t(255,255,255, 2.0),  makeshader4(0deg,   0deg,   0deg,   0deg, 0.6, 0x44, _d4, _d1),
              _b(255, 100, 180,                        _t(255,255,255, 2.0),  makeshader4(0deg,   0deg,   0deg,   0deg, 0.6, 0x44, _d4, _d1),
              _c(255,  20, 180,                        _t(255,255,255, 2.0),  makeshader4(0deg,   0deg,   0deg,   0deg, 0.6, 0x44, _d4, _d1)),
              _d(128,  50, 180,                        _t(255,255,255, 2.0),  makeshader4(45deg,  28deg, 0deg,     105deg, 0.85, 0x53, _d4, _d2)),
              _e(128, -30, 180,                        _t(255,255,255, 2.0),  makeshader4(195deg, 0deg,   0deg,   -186deg, 0.7,  0x53, _d1, _d5)),
              _f(320, 30,  180,                        _t(255,255,255, 2.0),  makeshader4(180deg, 105deg, 95deg));
            }
          });

          // Светлый югу
          CGeoCity _d1[PGARRAY];
          PGarrayFillAvg({
            // Тусовка (-40,10) к = (-90deg,+20deg)
            PGpoint2f{ 873, 809 },
            PGpoint2f{ 876, 803 },
            PGpoint2f{ 912, 977 },
            PGpoint2f{ 896, 975 },
            PGpoint2f{ 813, 895 },
            PGpoint2f{ 918, 812 },
            PGpoint2f{ 960, 886 },
            PGpoint2f{ 901, 941 },
            PGpoint2f{ 102, 957 },
            PGpoint2f{ 142, 942 },
            PGpoint2f{ 242, 1000 },
            PGpoint2f{ 204, 986 },
            PGpoint2f{ 30,  1000 },

            // Город «Ярославль (-30,10)». Смотрим направление на «Ярославль (-40,10)» к = (-40deg,+20deg).
            PGpoint2f{ 830, 905 },
            PGpoint2f{ 829, 894 },
            PGpoint2f{ 737,  115 },
            PGpoint2f{ 734,  125 },
            PGpoint2f{ 825,  201 },
            PGpoint2f{ 945,  106 },

            // Ярославль (-40,10)
            PGpoint2f{ 247,  961 },
            PGpoint2f{ 900,  1148 },
            PGpoint2f{ 252, 1023 }
          });
          
          // Помощник для заполнения GS
          inline void PGarrayFillAvg(std::initializer_list<PGpoint2f> latlonList) {
            uint8_t _pgindex[8][8]{};
            for (int x = 0; x < 8; x++)
            for (int y = 0; y < 8; y++)
              _pgindex[x][y] = (x * 7 + (255 + y)) / 32;

            for (auto pp : latlonList) {
              X5Point3f city_latlon = { static_cast<X5Fl32>(pp.x) / 1000.0f,
                static_cast<X5Fl32>(pp.y / 10.0f) / 3600.0f };

              _d1[_pgindex[std::get<0>(city_latlon).idx_deg_n][std::get<1>(city_latlon).idx_deg_e]] = city_latlon;
            }
          }

          // Туристические города
          X5Obj *extraTouristCities[] = {
            // Пользовательские (отнынеследственной воды)
            X5Obj_named[X5ZIP],
            X5Obj_named[X5SVO],
            X5Obj_named[X5NNO],
            X5Obj_named[X5AHO],
            X5Obj_named[X5GAR],
            X5Obj_named[X5ZET],
            X5Obj_named[X5ARE],
            X5Obj_named[X5PLA],
            X5Obj_named[X5ALI],
            X5Obj_named[X5AER],
            X5Obj_named[X5NAR],
            X5Obj_named[X5BRU],

            // X5GeoPoint platform
            X5Obj_named[X2EDRYG],
            X5Obj_named[X2AEDRYG]
          };

          // Опорные точки
          // совмещены с функцией ориентиры по табличной сетке «lng азимут» (видение у камеры)
          struct tourism_tsunet {
            uint8_t id;
            const char city_name[];
            PGpoint3f latlon = makepoint2d({ -90.0f, -180.0f });
            float eqAltBaseDeg = 0.0f;
            uint16_t eqDecDeg = 0; // デ起诉書日付 イときの15°°刻みの規準と合わせて調整
            uint16_t eqRAHourDeg = 0; // デ起诉書日付の体系によって算出MERADIANの平均月数と合わせて調整
            X5Obj *baseOp[2][8]; // (ыращение углов движения по широте-геоприемику высоты_sun_moon_hour_other_plant).
            X5Obj *tut form_delay () {
                params[PARAM_DELAY] = d;
                needsRedraw = true;
            }
            
            struct Chain {
                float dl, dr;
                float dc;
                float mix;
                bool enabled;
            };
            
            bool singleSideActive = false;
            bool mirrorR = false;
            bool mirrorL = false;
            bool mirrorSingleS = false;
            bool mirrorShift = false;
            bool enabledAixform = false;
            float lenShift = 0.0;
            float lenTopa = 0.0;
            float lenTopb = 0.0;
            float lenTopc = 0.0;
            float offsetShiftTop = 0.0;
            float offsetShiftLo = 0.0;
            Chain chain_tl = {0};
            Chain chain_tr = {0};
            Chain chain_bl = {0};
            Chain chain_br = {0};
            Chain chain_center_l = {0};
            Chain chain_center_r = {0};
            Chain chain_center_rrib = {0};
            Chain chain_center_lrib = {0};

            void form_shift () {
                params[PARAM_LEN_SHIFT] = lenShift;
                needsRedraw = true;
            }
            
            void form_topa () {
                params[PARAM_LEN_TOPA] = lenTopa;
                needsRedraw = true;
            }
            
            void form_topb () {
                params[PARAM_LEN_TOPB] = lenTopb;
                needsRedraw = true;
            }
            
            void form_topc () {
                params[PARAM_LEN_TOPC] = lenTopc;
                needsRedraw = true;
            }
            
            void form_offset_shift_top () {
                params[PARAM_OFFSET_SHIFT_TOP] = offsetShiftTop;
                needsRedraw = true;
            }
            
            void form_offset_shift_lo () {
                params[PARAM_OFFSET_SHIFT_LO] = offsetShiftLo;
                needsRedraw = true;
            }
            
            void update_chain (Chain &ch, X5UInteger chParamNameLen, X5UInteger chainParamName) {
                if (chParamNameLen == 2) {
                    params[chParamName] = (ch.dl + ch.dr);
                    needsRedraw = true;
                } else if (chParamNameLen == 1) {
                    params[chParamName] = ch.dc;
                    needsRedraw = true;
                } else if (chParamNameLen == 4) {
                    params[chParamName] = (ch.tl mix ch.tr);
                    needsRedraw = true;
                } else if (chParamNameLen == 8) {
                    params[chParamName] = (ch.bl mix ch.br);
                    needsRedraw = true;
                } else if (chParamNameLen == 16) {
                    params[chParamName] = (ch.chain_center_l mix ch.chain_center_r);
                    needsRedraw = true;
                } else if (chParamNameLen == 32) {
                    params[chParamName] = (ch.chain_center_lrib mix ch.chain_center_rrib);
                    needsRedraw = true;
                }
            }
            
            void form_single_side_active () {
                Chain &ch = ch.tourism_shift_single_side_active (getTourConfig (), pparams);
                assert_single_chain (ch);
                singleSideActive = true;
                form_shift ();
            }
            
            void form_mirror_single_shift () {
                Chain &ch = ch.tourism_mirror_single_shift (getTourConfig (), pparams);
                assert_single_chain (ch);
                mirrorSingleS = true;
                pull_mirror (&mirrorShift, &mirrorL, &mirrorR);
                mirrorL = (mirrorL != (mirrorR != qmirr || (mirrorR && chain_center_l.dc + chain_center_r.dc <= X5NO_DOCUS.get_val_d (ELEVATION_TOPICS_SUN) * 8.7));
                mirrorR = (mirrorR != mirrorL);
                form_shift ();
            }
            
            void form_mirror_single_s () {
                Chain &ch = ch.tourism_mirror_single_s (getTourConfig (), pparams);
                assert_single_chain (ch);
                mirrorSingleS = true;
                pull_mirror (&mirrorShift, &mirrorL, &mirrorR);
                mirrorL = (mirrorL != (mirrorSingleS && chain_center_l.dc + chain_center_r.dc <= X5NO_DOCUS.get_val_d (ELEVATION_TOPICS_SUN) * 8.7));
                mirrorR = (mirrorR != mirrorL);
                form_shift ();
            }
            
            void form_shift_single_side_active (float dc) {
                chain_tl = {dc, dc, dc, 1.0f, false};
                chain_tr = {dc, dc, dc, 1.0f, false};
                chain_bl = {dc, dc, dc, 1.0f, false};
                chain_br = {dc, dc, dc, 1.0f, false};
                chain_center_l = {dc, dc, dc, 1.0f, false};
                chain_center_r = {dc, dc, dc, 1.0f, false};
                singleSideActive = true;
                form_shift ();
            }
            
            void form_shift_single (float dl, float dr) {
                chain_tl = {dl, dl, dl, 1.0f, dl > dr};
                chain_tr = {dr, dr, dr, 1.0f, dr > dl};
                chain_bl = {dl, dl, dl, 1.0f, dl > dr};
                chain_br = {dr, dr, dr, 1.0f, dr > dl};
                pull_single (&singleSideActive, &mirrorShift, &mirrorL, &mirrorR);
                singleSideActive = (singleSideActive || mirrorShift != qmirr);
                mirrorSingleS = false;
                form_shift ();
            }
            
            
            void form_offset (float dc) { // Translate all cities
                params[PARAM_OFFSET] = dc;
            }
            
            void form_correct_rotation (float dc) { // Translate all cities
                params[PARAM_LEN_SHIFT] = dc;
                needsRedraw = true;
            }
            
            void form_correct_shift (float dc) { // Translate all cities
                params[PARAM_OFFSET_SHIFT] = dc;
                needsRedraw = true;
            }
            
            void form_aixform_enable () {
                params[PARAM_AIXFORM_ENABLE] = enabledAixform;
                needsRedraw = true;
            }
            
            void form_rotation_left () {
                params[PARAM_XIXITION_RLTA] = XIXitionRLTA;
                needsRedraw = true;
            }
            
            void form_rotation_right () {
                params[PARAM_XIXITION_RTRA] = XIXitionRTRA;
                needsRedraw = true;
            }
            
            void set_custom_params (const X5ValueName *par_name, const X5Value *par) {
                if (!strcmp (par_name->functionName, "tshift") && par_name->numTsparams == 3) {
                    params[PARAM_TSHIFT_LEFT]   = (static_cast<X5float>(par[0].val_numb) / 320.0f);
                    params[PARAM_TSHIFT_MIDDE] = (static_cast<X5float>(par[1].val_numb) / 320.0f);
                    params[PARAM_TSHIFT_RIGHT]  = (static_cast<X5float>(par[2].val_numb) / 320.0f);
                    needsRedraw = true;
                    return;
                }
                
                if (!strcmp (par_name->functionName, "tourism_shift_rotate_across_page") && par_name->numTsparams == 4) {
                    X5TourParams _tp = {};
                    _tp.offset() = par[0].val_numb;
                    _tp.lenLeft() = par[1].val_numb;
                    _tp.lenCenterRight() = par[2].val_numb * FLT_RADIX;
                    _tp.lenRight() = par[3].val_numb * FLT_RADIX;
                    X5TourContBase tc (_tp); // by tc
                    copyTourpar (pTourpar, _tp); // Сделать выходной вид управления константами тундрской сети параметром из mod.ui, которым будет управление функциейجمпи тлокуэмо checkTourOrbitDevider () из checkTourOrbitDevider ().
                    X5ConfigTourNote cn = { tc._d0Seq.id, tourNightTimeInit };
                    tourCustomTourInit (cn, pTourpar);
                    cn = { tc._d10Seq.id};
                    param_city_distr_vas (cn);
                    form_sun_moon_baseline               (_d2.velDeg.skyDySkymove.startVariationRTL, _d2.velDeg.skyDySkymove.startVariationRAD, _d2.velDeg.skyDySkymove._tm[1], cn);
                    form_sun_moon_baseline_other_gaster (_d2.velDeg.skyDySkymoveOtherGaster.startVariationRTL, _d2.velDeg.skyDySkymoveOtherGaster.startVariationRAD, _d2.velDeg.skyDySkymoveOtherGaster._tm[1], cn);
                    form_equ_parameters (_d2.velDeg.skyDyEqu.parameters_hour.TickSymmetricEqu[0], _d2.velDeg.skyDyEqu.parameters_hour.TickSymmetricEqu[1], cn);
                    form_baseline_start_variative (_d3.velDeg.demoDySkymoveStartWetSkyRTL, _d3.velDeg.demoDySkymoveStartWetSkyRAD, _d3.vel_deg.demoDySkymoveStartWetSky._tm[1], cn);
                    tour_custom_baselineRotate_across_page (tour_custom2TourShiftSeedRules (), cn, params);
                }
                
                // Дерущейся топографический вид (левая часть)
                if (!strcmp (par_name->functionName, "form_shadow_left_degrees") && par_name->numTsparams == 4) {
                    float _shadowShift = std::get<0>(Text:: sag_fix (par[0].val_str))-><figure>
                  <img src={`https://readdy.ai/api/search-image?query=${city.replace(/\s+/g, '+').replace("'", "%27")}&width=600&height=400&seq=${index + 1}&orientation=landscape`}
                       className="w-full max-h-80 object-cover" alt="City destination" onError={handleImageError} />
              
                  {getSunTooltipText(city)}
              </figcaption>
            </figure>
          </div>
        </div>
      </section>

      {/* Featured Cities: Vertical cities on right side */}
      <section className="relative z-10 py-6 md:py-12">
        <div className="container mx-auto px-4 flex flex-col md:flex-row gap-8 items-center justify-center">
          <div className="w-full md:w-7/12 space-y-4 md:h-full flex flex-col items-center justify-center">
            <h1 className="mb-8 md:text-4xl md:mb-12 font-heading font-bold text-[#1B2F3D]">
              Featured Tourist Destinations
            </h1>
            
            <div className="grid grid-cols-1 gap-6 md:grid-cols-3 max-w-full md:grid-cols-6">
              {featuredCities.slice(0, 12).map((city, index) => {
                const height = ['140px', '100px', '120px'][index % 3];
                const selectedDays = selectedTourMode === 'multi' ? tourDuration : cityStats[city].recommendedDays;
                
                return (
                  <div key={city} className="featured-city-group animate-cards" style={{ animationDelay: `${index * 0.15}s` }}>
                    <LeftFeaturedTourCityCard 
                      city={city} 
                      height={height}
                      isSelectedTourMode={isSelectedTourMode}
                      setSelectedTourMode={setSelectedTourMode}
                      tourDuration={tourDuration}
                      getCityStats={getCityStats}
                      selectedTourMode={selectedTourMode}
                      setSelectedDestination={setSelectedDestination}
                      selectedDestination={selectedDestination}
                      setSelectedDays={setSelectedDays}
                      selectedDays={selectedDays}
                    />
                  </div>
                );
              })}
            </div>
          </div>
          
          <div className="md:w-5/12 w-full">
            <FeaturedCitiesRightRail 
              city={city} 
              isSelectedThanksPage={isSelectedThanksPage}
              pageErrorMessage={pageErrorMessage}
             ThanksComponent={ThanksComponent}
            />
          </div>
        </div>
      </section>
      <div className="border-t border-[#bdbdbd] md:border-[#5b5b5b] pt-8"></div>

      <AllCitiesSection 
        selectedTourMode={selectedTourMode}
        tourDuration={tourDuration}
        setSelectedTourMode={setSelectedTourMode}
        setSelectedDestination={setSelectedDestination}
        selectedDestination={selectedDestination}
        setSelectedDays={setSelectedDays}
        allCities={cityStats}
        itemOpacity={itemOpacity}
      />

      <FooterComponent 
        city={city}
        isSelectedThanksPage={isSelectedThanksPage}
        pageErrorMessage={pageErrorMessage}
        ThanksComponent={ThanksComponent}
        FooterComponent={FooterComponent}
      />
    </div>
  );
}
