// Komponen Panel Verifikasi Odeh & Yallop
// Membandingkan hasil perhitungan Metode Peta (Best Time) vs Metode Menu (Sunset)
// untuk memverifikasi konsistensi implementasi kedua metode

import { HilalAPI } from '../services/api.js';

const VISIBILITY_DESCRIPTIONS = {
  A: { label: 'A - Mudah Terlihat', color: '#16a34a', bg: '#dcfce7' },
  B: { label: 'B - Terlihat', color: '#15803d', bg: '#bbf7d0' },
  C: { label: 'C - Butuh Alat Optik', color: '#ca8a04', bg: '#fef9c3' },
  D: { label: 'D - Alat Optik Saja', color: '#d97706', bg: '#fef3c7' },
  E: { label: 'E - Tidak Terlihat', color: '#dc2626', bg: '#fee2e2' },
  F: { label: 'F - Tidak Terlihat', color: '#991b1b', bg: '#fecaca' },
  G: { label: 'G - Sebelum Konjungsi', color: '#7c3aed', bg: '#ede9fe' },
  H: { label: 'H - Tidak Terbit', color: '#374151', bg: '#f3f4f6' },
  I: { label: 'I - Bulan Terbenam Dulu', color: '#1d4ed8', bg: '#dbeafe' },
  J: { label: 'J - G+I', color: '#5b21b6', bg: '#ede9fe' },
};

function codeStyle(code) {
  const info = VISIBILITY_DESCRIPTIONS[code] || { color: '#374151', bg: '#f3f4f6' };
  return `color: ${info.color}; background: ${info.bg}; padding: 2px 6px; border-radius: 4px; font-weight: bold; font-size: 0.85em;`;
}

function matchBadge(match) {
  return match
    ? `<span style="color:#16a34a;font-weight:bold;">✓ Sama</span>`
    : `<span style="color:#dc2626;font-weight:bold;">✗ Beda</span>`;
}

function fmt(val, dec = 4) {
  if (val === null || val === undefined || isNaN(val)) return '—';
  return Number(val).toFixed(dec);
}

function fmtDiff(val, dec = 4) {
  if (val === null || val === undefined || isNaN(val)) return '—';
  const n = Number(val);
  const sign = n >= 0 ? '+' : '';
  const color = Math.abs(n) < 0.01 ? '#16a34a' : Math.abs(n) < 0.1 ? '#ca8a04' : '#dc2626';
  return `<span style="color:${color}">${sign}${n.toFixed(dec)}</span>`;
}

export class OdehYallopVerificationPanel extends HTMLElement {
  constructor() {
    super();
    this.api = new HilalAPI();
    this.isRunning = false;
    this.result = null;

    // Default: tanggal Ramadan 1447 dari rencana verifikasi
    const today = new Date();
    this.year = today.getFullYear();
    this.month = today.getMonth() + 1;
    this.day = today.getDate();
    this.isEvening = true;
    this.activeTab = 'odeh'; // 'odeh' atau 'yallop'
  }

  connectedCallback() {
    this.render();
    this.setupEventListeners();
  }

  render() {
    this.innerHTML = `
      <div class="verification-panel" style="padding: 16px;">

        <!-- Header -->
        <div style="margin-bottom: 20px;">
          <h3 style="font-size: 1.1rem; font-weight: 700; margin: 0 0 6px 0;">
            🔬 Verifikasi Odeh &amp; Yallop
          </h3>
          <p style="font-size: 0.85rem; color: var(--fallback-bc,oklch(var(--bc)/0.7)); margin: 0;">
            Membandingkan <strong>Metode Peta</strong> (Best Time = Matahari Terbenam + 4/9 × LagTime)
            dengan <strong>Metode Menu</strong> (Odeh: saat Terbenam, Yallop: Best Time)
          </p>
        </div>

        <!-- Input Controls -->
        <div class="verification-controls" style="
          display: flex;
          flex-wrap: wrap;
          gap: 12px;
          align-items: flex-end;
          margin-bottom: 20px;
          padding: 16px;
          background: var(--fallback-b2,oklch(var(--b2)/1));
          border-radius: 12px;
          border: 1px solid var(--fallback-bc,oklch(var(--bc)/0.1));
        ">
          <div style="display: flex; flex-direction: column; gap: 4px;">
            <label style="font-size: 0.75rem; font-weight: 600; color: var(--fallback-bc,oklch(var(--bc)/0.6));">TAHUN</label>
            <input type="number" id="verif-year" value="${this.year}" min="2000" max="2100" style="
              width: 90px;
              padding: 6px 10px;
              border: 1px solid var(--fallback-bc,oklch(var(--bc)/0.2));
              border-radius: 8px;
              background: var(--fallback-b1,oklch(var(--b1)/1));
              font-size: 0.9rem;
            ">
          </div>
          <div style="display: flex; flex-direction: column; gap: 4px;">
            <label style="font-size: 0.75rem; font-weight: 600; color: var(--fallback-bc,oklch(var(--bc)/0.6));">BULAN</label>
            <input type="number" id="verif-month" value="${this.month}" min="1" max="12" style="
              width: 70px;
              padding: 6px 10px;
              border: 1px solid var(--fallback-bc,oklch(var(--bc)/0.2));
              border-radius: 8px;
              background: var(--fallback-b1,oklch(var(--b1)/1));
              font-size: 0.9rem;
            ">
          </div>
          <div style="display: flex; flex-direction: column; gap: 4px;">
            <label style="font-size: 0.75rem; font-weight: 600; color: var(--fallback-bc,oklch(var(--bc)/0.6));">HARI</label>
            <input type="number" id="verif-day" value="${this.day}" min="1" max="31" style="
              width: 70px;
              padding: 6px 10px;
              border: 1px solid var(--fallback-bc,oklch(var(--bc)/0.2));
              border-radius: 8px;
              background: var(--fallback-b1,oklch(var(--b1)/1));
              font-size: 0.9rem;
            ">
          </div>
          <div style="display: flex; flex-direction: column; gap: 4px;">
            <label style="font-size: 0.75rem; font-weight: 600; color: var(--fallback-bc,oklch(var(--bc)/0.6));">WAKTU</label>
            <select id="verif-evening" style="
              padding: 6px 10px;
              border: 1px solid var(--fallback-bc,oklch(var(--bc)/0.2));
              border-radius: 8px;
              background: var(--fallback-b1,oklch(var(--b1)/1));
              font-size: 0.9rem;
            ">
              <option value="true" ${this.isEvening ? 'selected' : ''}>🌆 Sore (Hilal Baru)</option>
              <option value="false" ${!this.isEvening ? 'selected' : ''}>🌅 Pagi (Hilal Tua)</option>
            </select>
          </div>
          <div style="display: flex; flex-direction: column; gap: 4px;">
            <label style="font-size: 0.75rem; font-weight: 600; opacity: 0;">-</label>
            <button id="run-verif-btn" style="
              padding: 8px 20px;
              background: var(--fallback-p,oklch(var(--p)/1));
              color: var(--fallback-pc,oklch(var(--pc)/1));
              border: none;
              border-radius: 8px;
              cursor: pointer;
              font-weight: 600;
              font-size: 0.9rem;
              white-space: nowrap;
            " ${this.isRunning ? 'disabled' : ''}>
              ${this.isRunning ? '⏳ Menghitung...' : '▶ Jalankan Verifikasi'}
            </button>
          </div>
          <div style="display: flex; flex-direction: column; gap: 4px;">
            <label style="font-size: 0.75rem; font-weight: 600; opacity: 0;">-</label>
            <button id="preset-ramadan-btn" style="
              padding: 8px 14px;
              background: transparent;
              color: var(--fallback-p,oklch(var(--p)/1));
              border: 1px solid var(--fallback-p,oklch(var(--p)/1));
              border-radius: 8px;
              cursor: pointer;
              font-size: 0.8rem;
              white-space: nowrap;
            ">
              Preset: Ramadan 1447
            </button>
          </div>
        </div>

        <!-- Loading State -->
        <div id="verif-loading" style="display: none; text-align: center; padding: 40px; color: var(--fallback-bc,oklch(var(--bc)/0.5));">
          <div style="font-size: 2rem; margin-bottom: 10px;">⏳</div>
          <p>Menghitung untuk 12 lokasi uji... (dapat memakan waktu beberapa detik)</p>
        </div>

        <!-- Error State -->
        <div id="verif-error" style="display: none; padding: 16px; background: #fee2e2; border: 1px solid #fca5a5; border-radius: 8px; color: #991b1b; margin-bottom: 16px;">
        </div>

        <!-- Results -->
        <div id="verif-results" style="display: ${this.result ? 'block' : 'none'};">
          ${this.renderResults()}
        </div>

        <!-- Info Box -->
        <div style="
          margin-top: 20px;
          padding: 16px;
          background: var(--fallback-b2,oklch(var(--b2)/1));
          border-radius: 12px;
          border-left: 4px solid var(--fallback-p,oklch(var(--p)/1));
          font-size: 0.82rem;
        ">
          <p style="margin: 0 0 8px 0; font-weight: 600;">📌 Catatan Metodologi:</p>
          <ul style="margin: 0; padding-left: 18px; line-height: 1.7;">
            <li><strong>Odeh Peta:</strong> Dihitung pada <em>Best Time</em> = Matahari Terbenam + 4/9 × LagTime</li>
            <li><strong>Odeh Menu:</strong> Dihitung pada saat <em>Matahari Terbenam</em> (sunset). Perbedaan kode dapat terjadi karena perbedaan waktu observasi.</li>
            <li><strong>Yallop Peta & Menu:</strong> Keduanya menggunakan <em>Best Time</em>, sehingga perbedaan mencerminkan variasi implementasi algoritma.</li>
            <li>Lokasi uji: 12 lokasi dari Asia, Timur Tengah, Eropa, Amerika, dan Oseania.</li>
          </ul>
        </div>
      </div>
    `;
  }

  renderResults() {
    if (!this.result) return '';

    const r = this.result;
    return `
      <!-- Summary Header -->
      <div style="
        display: flex;
        flex-wrap: wrap;
        gap: 16px;
        margin-bottom: 20px;
        padding: 16px;
        background: var(--fallback-b2,oklch(var(--b2)/1));
        border-radius: 12px;
      ">
        <div style="flex: 1; min-width: 200px;">
          <p style="margin: 0 0 4px 0; font-size: 0.75rem; font-weight: 600; color: var(--fallback-bc,oklch(var(--bc)/0.6));">TANGGAL UJI</p>
          <p style="margin: 0; font-size: 1rem; font-weight: 700;">${r.date} ${r.is_evening ? '(Sore)' : '(Pagi)'}</p>
        </div>
        <div style="flex: 1; min-width: 200px;">
          <p style="margin: 0 0 4px 0; font-size: 0.75rem; font-weight: 600; color: var(--fallback-bc,oklch(var(--bc)/0.6));">KONJUNGSI JD</p>
          <p style="margin: 0; font-size: 0.9rem; font-family: monospace;">${r.conjunction_jd.toFixed(6)}</p>
        </div>
        <div style="flex: 1; min-width: 160px;">
          <p style="margin: 0 0 4px 0; font-size: 0.75rem; font-weight: 600; color: var(--fallback-bc,oklch(var(--bc)/0.6));">ODEH MATCH</p>
          <p style="margin: 0; font-size: 1.1rem; font-weight: 700; color: ${r.odeh_match_pct >= 70 ? '#16a34a' : '#dc2626'};">
            ${r.odeh_matches}/${r.total_locations} (${r.odeh_match_pct.toFixed(0)}%)
          </p>
        </div>
        <div style="flex: 1; min-width: 160px;">
          <p style="margin: 0 0 4px 0; font-size: 0.75rem; font-weight: 600; color: var(--fallback-bc,oklch(var(--bc)/0.6));">YALLOP MATCH</p>
          <p style="margin: 0; font-size: 1.1rem; font-weight: 700; color: ${r.yallop_match_pct >= 70 ? '#16a34a' : '#dc2626'};">
            ${r.yallop_matches}/${r.total_locations} (${r.yallop_match_pct.toFixed(0)}%)
          </p>
        </div>
      </div>

      <!-- Tab Switcher + Export Buttons -->
      <div style="display: flex; gap: 8px; margin-bottom: 16px; flex-wrap: wrap; align-items: center; justify-content: space-between;">
        <div style="display: flex; gap: 8px;">
          <button id="tab-odeh-btn" style="
            padding: 8px 20px;
            border-radius: 8px;
            border: 2px solid ${this.activeTab === 'odeh' ? 'var(--fallback-p,oklch(var(--p)/1))' : 'transparent'};
            background: ${this.activeTab === 'odeh' ? 'var(--fallback-p,oklch(var(--p)/1))' : 'var(--fallback-b2,oklch(var(--b2)/1))'};
            color: ${this.activeTab === 'odeh' ? 'var(--fallback-pc,oklch(var(--pc)/1))' : 'inherit'};
            font-weight: 600;
            cursor: pointer;
            font-size: 0.9rem;
          ">📊 Odeh</button>
          <button id="tab-yallop-btn" style="
            padding: 8px 20px;
            border-radius: 8px;
            border: 2px solid ${this.activeTab === 'yallop' ? 'var(--fallback-p,oklch(var(--p)/1))' : 'transparent'};
            background: ${this.activeTab === 'yallop' ? 'var(--fallback-p,oklch(var(--p)/1))' : 'var(--fallback-b2,oklch(var(--b2)/1))'};
            color: ${this.activeTab === 'yallop' ? 'var(--fallback-pc,oklch(var(--pc)/1))' : 'inherit'};
            font-weight: 600;
            cursor: pointer;
            font-size: 0.9rem;
          ">📊 Yallop</button>
        </div>
        <div style="display: flex; gap: 8px;">
          <button id="export-report-txt" style="
            padding: 7px 16px;
            background: transparent;
            color: #0891b2;
            border: 1px solid #0891b2;
            border-radius: 8px;
            cursor: pointer;
            font-size: 0.82rem;
            font-weight: 600;
            white-space: nowrap;
          ">📄 Ekspor TXT</button>
          <button id="export-report-json" style="
            padding: 7px 16px;
            background: transparent;
            color: #7c3aed;
            border: 1px solid #7c3aed;
            border-radius: 8px;
            cursor: pointer;
            font-size: 0.82rem;
            font-weight: 600;
            white-space: nowrap;
          ">{ } Ekspor JSON</button>
        </div>
      </div>

      <!-- Odeh Table -->
      <div id="tab-odeh-content" style="display: ${this.activeTab === 'odeh' ? 'block' : 'none'}; overflow-x: auto;">
        ${this.renderOdehTable(r.locations)}
      </div>

      <!-- Yallop Table -->
      <div id="tab-yallop-content" style="display: ${this.activeTab === 'yallop' ? 'block' : 'none'}; overflow-x: auto;">
        ${this.renderYallopTable(r.locations)}
      </div>
    `;
  }

  renderOdehTable(locations) {
    const rows = locations.map(loc => `
      <tr style="background: ${loc.odeh_codes_match ? 'transparent' : '#fff0f0'};">
        <td style="padding: 8px 10px; font-weight: 600; white-space: nowrap; font-size: 0.85rem;">${loc.location_name}</td>
        <td style="padding: 8px 6px; text-align: center; font-size: 0.8rem;">${loc.latitude.toFixed(2)}°, ${loc.longitude.toFixed(2)}°</td>
        <td style="padding: 8px 6px; text-align: center;">
          <span style="${codeStyle(loc.odeh_map_code)}">${loc.odeh_map_code}</span>
        </td>
        <td style="padding: 8px 6px; text-align: center;">
          <span style="${codeStyle(loc.odeh_menu_code)}">${loc.odeh_menu_code}</span>
        </td>
        <td style="padding: 8px 6px; text-align: center; font-size: 0.85rem;">${matchBadge(loc.odeh_codes_match)}</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmt(loc.odeh_map_arcv)}°</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmt(loc.odeh_menu_arcv)}°</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmtDiff(loc.odeh_arcv_diff)}°</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmt(loc.odeh_map_width)}'</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmt(loc.odeh_menu_width)}'</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmtDiff(loc.odeh_width_diff)}'</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmt(loc.odeh_map_lag_hours, 2)}j</td>
      </tr>
    `).join('');

    return `
      <table style="width: 100%; border-collapse: collapse; font-size: 0.82rem; min-width: 900px;">
        <thead>
          <tr style="background: var(--fallback-b3,oklch(var(--b3)/1)); text-align: left;">
            <th rowspan="2" style="padding: 8px 10px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); white-space: nowrap;">Lokasi</th>
            <th rowspan="2" style="padding: 8px 6px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center;">Koordinat</th>
            <th colspan="2" style="padding: 6px; border-bottom: 1px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; color: #ca8a04;">Kode Visibilitas</th>
            <th rowspan="2" style="padding: 8px 6px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center;">Status</th>
            <th colspan="3" style="padding: 6px; border-bottom: 1px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; color: #2563eb;">ARCV (°)</th>
            <th colspan="3" style="padding: 6px; border-bottom: 1px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; color: #7c3aed;">Lebar Sabit (')</th>
            <th rowspan="2" style="padding: 8px 6px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; white-space: nowrap;">Lag Time</th>
          </tr>
          <tr style="background: var(--fallback-b3,oklch(var(--b3)/1));">
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Peta</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Menu</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Peta</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Menu</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Δ</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Peta</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Menu</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Δ</th>
          </tr>
        </thead>
        <tbody>
          ${rows}
        </tbody>
      </table>
      <p style="margin-top: 8px; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.5));">
        * Peta = Metode Peta (Best Time), Menu = Metode Menu (Sunset untuk Odeh).
        Baris merah = kode berbeda. Δ = Peta - Menu.
      </p>
    `;
  }

  renderYallopTable(locations) {
    const rows = locations.map(loc => `
      <tr style="background: ${loc.yallop_codes_match ? 'transparent' : '#fff0f0'};">
        <td style="padding: 8px 10px; font-weight: 600; white-space: nowrap; font-size: 0.85rem;">${loc.location_name}</td>
        <td style="padding: 8px 6px; text-align: center; font-size: 0.8rem;">${loc.latitude.toFixed(2)}°, ${loc.longitude.toFixed(2)}°</td>
        <td style="padding: 8px 6px; text-align: center;">
          <span style="${codeStyle(loc.yallop_map_code)}">${loc.yallop_map_code}</span>
        </td>
        <td style="padding: 8px 6px; text-align: center;">
          <span style="${codeStyle(loc.yallop_menu_code)}">${loc.yallop_menu_code}</span>
        </td>
        <td style="padding: 8px 6px; text-align: center; font-size: 0.85rem;">${matchBadge(loc.yallop_codes_match)}</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmt(loc.yallop_map_arcv)}°</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmt(loc.yallop_menu_arcv)}°</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmtDiff(loc.yallop_arcv_diff)}°</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmt(loc.yallop_map_q_value)}</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmt(loc.yallop_menu_q_value)}</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmtDiff(loc.yallop_q_diff)}</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmt(loc.yallop_map_width)}'</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmtDiff(loc.yallop_width_diff)}'</td>
        <td style="padding: 8px 6px; text-align: right; font-size: 0.8rem; font-family: monospace;">${fmt(loc.yallop_map_lag_hours, 2)}j</td>
      </tr>
    `).join('');

    return `
      <table style="width: 100%; border-collapse: collapse; font-size: 0.82rem; min-width: 1000px;">
        <thead>
          <tr style="background: var(--fallback-b3,oklch(var(--b3)/1)); text-align: left;">
            <th rowspan="2" style="padding: 8px 10px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); white-space: nowrap;">Lokasi</th>
            <th rowspan="2" style="padding: 8px 6px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center;">Koordinat</th>
            <th colspan="2" style="padding: 6px; border-bottom: 1px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; color: #ca8a04;">Kode</th>
            <th rowspan="2" style="padding: 8px 6px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center;">Status</th>
            <th colspan="3" style="padding: 6px; border-bottom: 1px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; color: #2563eb;">ARCV (°)</th>
            <th colspan="3" style="padding: 6px; border-bottom: 1px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; color: #7c3aed;">Q-Value</th>
            <th colspan="2" style="padding: 6px; border-bottom: 1px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; color: #0891b2;">Lebar (')</th>
            <th rowspan="2" style="padding: 8px 6px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; white-space: nowrap;">Lag Time</th>
          </tr>
          <tr style="background: var(--fallback-b3,oklch(var(--b3)/1));">
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Peta</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Menu</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Peta</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Menu</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Δ</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Peta</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Menu</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Δ</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Peta</th>
            <th style="padding: 6px 6px 8px; border-bottom: 2px solid var(--fallback-bc,oklch(var(--bc)/0.1)); text-align: center; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.6));">Δ</th>
          </tr>
        </thead>
        <tbody>
          ${rows}
        </tbody>
      </table>
      <p style="margin-top: 8px; font-size: 0.75rem; color: var(--fallback-bc,oklch(var(--bc)/0.5));">
        * Peta = Metode Peta (Best Time), Menu = Metode Menu (juga Best Time untuk Yallop).
        Baris merah = kode berbeda. Δ = Peta - Menu.
      </p>
    `;
  }

  switchTab(tab) {
    this.activeTab = tab;
    const odehContent = this.querySelector('#tab-odeh-content');
    const yallopContent = this.querySelector('#tab-yallop-content');
    const odehBtn = this.querySelector('#tab-odeh-btn');
    const yallopBtn = this.querySelector('#tab-yallop-btn');

    if (!odehContent || !yallopContent) return;

    if (tab === 'odeh') {
      odehContent.style.display = 'block';
      yallopContent.style.display = 'none';
      if (odehBtn) {
        odehBtn.style.background = 'var(--fallback-p,oklch(var(--p)/1))';
        odehBtn.style.color = 'var(--fallback-pc,oklch(var(--pc)/1))';
        odehBtn.style.border = '2px solid var(--fallback-p,oklch(var(--p)/1))';
      }
      if (yallopBtn) {
        yallopBtn.style.background = 'var(--fallback-b2,oklch(var(--b2)/1))';
        yallopBtn.style.color = 'inherit';
        yallopBtn.style.border = '2px solid transparent';
      }
    } else {
      odehContent.style.display = 'none';
      yallopContent.style.display = 'block';
      if (yallopBtn) {
        yallopBtn.style.background = 'var(--fallback-p,oklch(var(--p)/1))';
        yallopBtn.style.color = 'var(--fallback-pc,oklch(var(--pc)/1))';
        yallopBtn.style.border = '2px solid var(--fallback-p,oklch(var(--p)/1))';
      }
      if (odehBtn) {
        odehBtn.style.background = 'var(--fallback-b2,oklch(var(--b2)/1))';
        odehBtn.style.color = 'inherit';
        odehBtn.style.border = '2px solid transparent';
      }
    }
  }

  setupEventListeners() {
    const runBtn = this.querySelector('#run-verif-btn');
    const presetBtn = this.querySelector('#preset-ramadan-btn');

    if (runBtn) {
      runBtn.addEventListener('click', () => this.runVerification());
    }

    if (presetBtn) {
      presetBtn.addEventListener('click', () => {
        const yearInput = this.querySelector('#verif-year');
        const monthInput = this.querySelector('#verif-month');
        const dayInput = this.querySelector('#verif-day');
        if (yearInput) yearInput.value = '2026';
        if (monthInput) monthInput.value = '2';
        if (dayInput) dayInput.value = '17';
      });
    }
  }

  async runVerification() {
    if (this.isRunning) return;

    // Ambil nilai input
    const yearInput = this.querySelector('#verif-year');
    const monthInput = this.querySelector('#verif-month');
    const dayInput = this.querySelector('#verif-day');
    const eveningSelect = this.querySelector('#verif-evening');

    const year = parseInt(yearInput?.value || this.year);
    const month = parseInt(monthInput?.value || this.month);
    const day = parseInt(dayInput?.value || this.day);
    const isEvening = (eveningSelect?.value || 'true') === 'true';

    if (isNaN(year) || isNaN(month) || isNaN(day) || month < 1 || month > 12 || day < 1 || day > 31) {
      this.showError('Tanggal tidak valid. Periksa input tahun, bulan, dan hari.');
      return;
    }

    this.isRunning = true;
    this.updateRunButton(true);

    const loadingEl = this.querySelector('#verif-loading');
    const resultsEl = this.querySelector('#verif-results');
    const errorEl = this.querySelector('#verif-error');

    if (loadingEl) loadingEl.style.display = 'block';
    if (resultsEl) resultsEl.style.display = 'none';
    if (errorEl) errorEl.style.display = 'none';

    try {
      const result = await this.api.runOdehYallopVerification({
        year, month, day, isEvening
      });

      this.result = result;
      this.year = year;
      this.month = month;
      this.day = day;
      this.isEvening = isEvening;

      if (resultsEl) {
        resultsEl.innerHTML = this.renderResults();
        resultsEl.style.display = 'block';
        this.attachResultsListeners();
      }

    } catch (error) {
      console.error('Verification error:', error);
      this.showError(error.message || 'Terjadi kesalahan saat menjalankan verifikasi.');
    } finally {
      this.isRunning = false;
      this.updateRunButton(false);
      if (loadingEl) loadingEl.style.display = 'none';
    }
  }

  showError(message) {
    const errorEl = this.querySelector('#verif-error');
    if (errorEl) {
      errorEl.innerHTML = `❌ ${message}`;
      errorEl.style.display = 'block';
    }
  }

  updateRunButton(running) {
    const btn = this.querySelector('#run-verif-btn');
    if (btn) {
      btn.disabled = running;
      btn.textContent = running ? '⏳ Menghitung...' : '▶ Jalankan Verifikasi';
    }
  }

  // Attach listeners untuk tombol-tombol yang ada di dalam #verif-results
  attachResultsListeners() {
    const odehBtn = this.querySelector('#tab-odeh-btn');
    const yallopBtn = this.querySelector('#tab-yallop-btn');
    const exportTxt = this.querySelector('#export-report-txt');
    const exportJson = this.querySelector('#export-report-json');

    if (odehBtn) odehBtn.addEventListener('click', () => this.switchTab('odeh'));
    if (yallopBtn) yallopBtn.addEventListener('click', () => this.switchTab('yallop'));
    if (exportTxt) exportTxt.addEventListener('click', () => this.downloadReport('txt'));
    if (exportJson) exportJson.addEventListener('click', () => this.downloadReport('json'));
  }

  // Analisis temuan berdasarkan data hasil verifikasi
  analyzeFindings(r) {
    const odehDiff = r.locations.filter(l => !l.odeh_codes_match);
    const yallopDiff = r.locations.filter(l => !l.yallop_codes_match);

    const avgOdehArcvDiff = r.locations.reduce((s, l) => s + Math.abs(l.odeh_arcv_diff), 0) / r.locations.length;
    const avgYallopArcvDiff = r.locations.reduce((s, l) => s + Math.abs(l.yallop_arcv_diff), 0) / r.locations.length;
    const avgYallopQDiff = r.locations.reduce((s, l) => s + Math.abs(l.yallop_q_diff), 0) / r.locations.length;

    const findings = [];

    // Temuan 1: Odeh - perbedaan waktu observasi
    if (odehDiff.length > 0) {
      findings.push(
        `[ODEH] ${odehDiff.length} dari ${r.total_locations} lokasi memiliki kode visibilitas berbeda antara ` +
        `Metode Peta (Best Time) dan Metode Menu (Sunset). Ini DIHARAPKAN karena ` +
        `kedua metode menggunakan waktu observasi yang berbeda.`
      );
      findings.push(
        `  Lokasi berbeda: ${odehDiff.map(l => `${l.location_name} (Peta:${l.odeh_map_code} vs Menu:${l.odeh_menu_code})`).join(', ')}`
      );
    } else {
      findings.push(`[ODEH] Semua ${r.total_locations} lokasi memiliki kode visibilitas yang SAMA meskipun ` +
        `waktu observasi berbeda (Best Time vs Sunset). Hal ini menunjukkan saat/kondisi ` +
        `bulan yang sama secara umum di semua lokasi pada tanggal ini.`);
    }
    findings.push(`  Rata-rata selisih ARCV Odeh: ${avgOdehArcvDiff.toFixed(4)}°`);

    findings.push('');

    // Temuan 2: Yallop - keduanya Best Time
    if (yallopDiff.length > 0) {
      findings.push(
        `[YALLOP] ${yallopDiff.length} dari ${r.total_locations} lokasi memiliki kode berbeda antara ` +
        `Metode Peta dan Metode Menu. Karena keduanya menggunakan Best Time, ` +
        `perbedaan ini mengindikasikan adanya VARIASI IMPLEMENTASI ALGORITMA.`
      );
      findings.push(
        `  Lokasi berbeda: ${yallopDiff.map(l => `${l.location_name} (Peta:${l.yallop_map_code} vs Menu:${l.yallop_menu_code})`).join(', ')}`
      );
      findings.push(`  Penyebab potensial: perbedaan sumber posisi benda langit (geosentris vs toposentris), ` +
        `atau perbedaan presisi perhitungan sunset/moonset.`);
    } else {
      findings.push(`[YALLOP] Semua ${r.total_locations} lokasi memiliki kode visibilitas yang SAMA antara ` +
        `Metode Peta dan Metode Menu. Implementasi keduanya KONSISTEN.`);
    }
    findings.push(`  Rata-rata selisih ARCV Yallop: ${avgYallopArcvDiff.toFixed(4)}°`);
    findings.push(`  Rata-rata selisih Q-Value Yallop: ${avgYallopQDiff.toFixed(4)}`);

    findings.push('');

    // Temuan 3: Konsistensi implementasi
    const totalMatch = r.odeh_matches + r.yallop_matches;
    const totalPossible = r.total_locations * 2;
    const overallPct = (totalMatch / totalPossible * 100).toFixed(0);
    findings.push(`[KESELURUHAN] Tingkat konsistensi implementasi: ${totalMatch}/${totalPossible} (${overallPct}%)`);

    if (Number(overallPct) >= 85) {
      findings.push(`  KESIMPULAN: Implementasi Odeh dan Yallop SANGAT KONSISTEN. ` +
        `Perbedaan yang ada terutama disebabkan oleh perbedaan waktu observasi yang memang disengaja.`);
    } else if (Number(overallPct) >= 70) {
      findings.push(`  KESIMPULAN: Implementasi cukup konsisten, namun perlu REVIEW lebih lanjut ` +
        `pada lokasi-lokasi yang berbeda untuk memastikan tidak ada bug pada implementasi.`);
    } else {
      findings.push(`  KESIMPULAN: Terdapat KETIDAKKONSISTENAN SIGNIFIKAN yang perlu diinvestigasi ` +
        `lebih lanjut. Kemungkinan ada bug pada salah satu implementasi.`);
    }

    return findings;
  }

  // Generate laporan teks terformat
  generateReportText(r) {
    const sep = '='.repeat(72);
    const sep2 = '-'.repeat(72);
    const now = new Date().toLocaleString('id-ID');
    const findings = this.analyzeFindings(r);

    let txt = '';
    txt += sep + '\n';
    txt += 'LAPORAN VERIFIKASI KRITERIA ODEH & YALLOP\n';
    txt += 'Al Falak DPUA - Hisab Hilal Calculator\n';
    txt += sep + '\n\n';

    txt += 'INFORMASI UMUM\n' + sep2 + '\n';
    txt += `Tanggal Uji     : ${r.date} (${r.is_evening ? 'Sore/Evening' : 'Pagi/Morning'})\n`;
    txt += `Konjungsi JD    : ${r.conjunction_jd.toFixed(6)}\n`;
    txt += `Jumlah Lokasi   : ${r.total_locations}\n`;
    txt += `Waktu Laporan   : ${now}\n\n`;

    txt += 'RINGKASAN HASIL\n' + sep2 + '\n';
    txt += `Odeh   (Peta vs Menu) : ${r.odeh_matches}/${r.total_locations} sama (${r.odeh_match_pct.toFixed(1)}%)\n`;
    txt += `Yallop (Peta vs Menu) : ${r.yallop_matches}/${r.total_locations} sama (${r.yallop_match_pct.toFixed(1)}%)\n\n`;

    txt += 'CATATAN METODOLOGI\n' + sep2 + '\n';
    txt += 'Odeh Peta  : Best Time = Matahari Terbenam + (4/9 × LagTime)\n';
    txt += 'Odeh Menu  : Waktu Matahari Terbenam (Sunset)\n';
    txt += '             → Perbedaan kode WAJAR karena beda waktu observasi\n';
    txt += 'Yallop Peta: Best Time (sama dengan definisi Yallop)\n';
    txt += 'Yallop Menu: Best Time (sama)\n';
    txt += '             → Perbedaan kode menunjukkan variasi implementasi algoritma\n\n';

    txt += sep + '\n';
    txt += 'TABEL PERBANDINGAN - ODEH\n';
    txt += sep + '\n';
    const ohdr = 'Lokasi         |Peta|Menu|Match|  ARCV.Peta|  ARCV.Menu|     ΔARCV |  Lbr.Peta |  Lbr.Menu |     ΔLebar ';
    txt += ohdr + '\n' + '-'.repeat(ohdr.length) + '\n';
    for (const loc of r.locations) {
      const match = loc.odeh_codes_match ? 'Ya ' : 'Tdk';
      txt += `${loc.location_name.padEnd(15)}|${loc.odeh_map_code.padStart(4)}|${loc.odeh_menu_code.padStart(4)}|`;
      txt += `${match.padStart(5)}|`;
      txt += `${loc.odeh_map_arcv.toFixed(4).padStart(11)}|${loc.odeh_menu_arcv.toFixed(4).padStart(11)}|`;
      const arcvDiff = loc.odeh_arcv_diff >= 0 ? '+' + loc.odeh_arcv_diff.toFixed(4) : loc.odeh_arcv_diff.toFixed(4);
      txt += `${arcvDiff.padStart(11)}|`;
      txt += `${loc.odeh_map_width.toFixed(4).padStart(11)}|${loc.odeh_menu_width.toFixed(4).padStart(11)}|`;
      const wDiff = loc.odeh_width_diff >= 0 ? '+' + loc.odeh_width_diff.toFixed(4) : loc.odeh_width_diff.toFixed(4);
      txt += `${wDiff.padStart(11)}\n`;
    }
    txt += '\n';

    txt += sep + '\n';
    txt += 'TABEL PERBANDINGAN - YALLOP\n';
    txt += sep + '\n';
    const yhdr = 'Lokasi         |Peta|Menu|Match|  ARCV.Peta|  ARCV.Menu|     ΔARCV |   Q.Peta  |   Q.Menu  |      ΔQ   ';
    txt += yhdr + '\n' + '-'.repeat(yhdr.length) + '\n';
    for (const loc of r.locations) {
      const match = loc.yallop_codes_match ? 'Ya ' : 'Tdk';
      txt += `${loc.location_name.padEnd(15)}|${loc.yallop_map_code.padStart(4)}|${loc.yallop_menu_code.padStart(4)}|`;
      txt += `${match.padStart(5)}|`;
      txt += `${loc.yallop_map_arcv.toFixed(4).padStart(11)}|${loc.yallop_menu_arcv.toFixed(4).padStart(11)}|`;
      const arcvDiff = loc.yallop_arcv_diff >= 0 ? '+' + loc.yallop_arcv_diff.toFixed(4) : loc.yallop_arcv_diff.toFixed(4);
      txt += `${arcvDiff.padStart(11)}|`;
      txt += `${loc.yallop_map_q_value.toFixed(4).padStart(11)}|${loc.yallop_menu_q_value.toFixed(4).padStart(11)}|`;
      const qDiff = loc.yallop_q_diff >= 0 ? '+' + loc.yallop_q_diff.toFixed(4) : loc.yallop_q_diff.toFixed(4);
      txt += `${qDiff.padStart(11)}\n`;
    }
    txt += '\n';

    txt += sep + '\n';
    txt += 'TEMUAN DAN ANALISIS\n';
    txt += sep + '\n';
    findings.forEach(f => { txt += f + '\n'; });
    txt += '\n';

    txt += sep + '\n';
    txt += 'DATA DETAIL PER LOKASI\n';
    txt += sep + '\n';
    for (const loc of r.locations) {
      txt += `\n[${loc.location_name}] (${loc.latitude.toFixed(2)}°, ${loc.longitude.toFixed(2)}°, TZ${loc.timezone >= 0 ? '+' : ''}${loc.timezone})\n`;
      txt += `  ODEH:\n`;
      txt += `    Peta (Best Time) : Kode=${loc.odeh_map_code}, ARCL=${loc.odeh_map_arcl.toFixed(4)}°, ARCV=${loc.odeh_map_arcv.toFixed(4)}°, DAZ=${loc.odeh_map_daz.toFixed(4)}°, W=${loc.odeh_map_width.toFixed(4)}', V=${loc.odeh_map_v_value.toFixed(4)}, LagTime=${loc.odeh_map_lag_hours.toFixed(3)}j\n`;
      txt += `    Menu (Sunset)    : Kode=${loc.odeh_menu_code}, ARCV=${loc.odeh_menu_arcv.toFixed(4)}°, W=${loc.odeh_menu_width.toFixed(4)}', V=${loc.odeh_menu_v_value.toFixed(4)}\n`;
      txt += `    Selisih          : ΔARCV=${loc.odeh_arcv_diff >= 0 ? '+' : ''}${loc.odeh_arcv_diff.toFixed(4)}°, ΔW=${loc.odeh_width_diff >= 0 ? '+' : ''}${loc.odeh_width_diff.toFixed(4)}', Match=${loc.odeh_codes_match ? 'YA' : 'TIDAK'}\n`;
      txt += `  YALLOP:\n`;
      txt += `    Peta (Best Time) : Kode=${loc.yallop_map_code}, ARCL=${loc.yallop_map_arcl.toFixed(4)}°, ARCV=${loc.yallop_map_arcv.toFixed(4)}°, W=${loc.yallop_map_width.toFixed(4)}', Q=${loc.yallop_map_q_value.toFixed(4)}, LagTime=${loc.yallop_map_lag_hours.toFixed(3)}j\n`;
      txt += `    Menu (Best Time) : Kode=${loc.yallop_menu_code}, ARCV=${loc.yallop_menu_arcv.toFixed(4)}°, W=${loc.yallop_menu_width.toFixed(4)}', Q=${loc.yallop_menu_q_value.toFixed(4)}\n`;
      txt += `    Selisih          : ΔARCV=${loc.yallop_arcv_diff >= 0 ? '+' : ''}${loc.yallop_arcv_diff.toFixed(4)}°, ΔQ=${loc.yallop_q_diff >= 0 ? '+' : ''}${loc.yallop_q_diff.toFixed(4)}, Match=${loc.yallop_codes_match ? 'YA' : 'TIDAK'}\n`;
    }

    txt += '\n' + sep + '\n';
    txt += `Laporan dihasilkan oleh: Al Falak DPUA - Hisab Hilal Calculator\n`;
    txt += `Waktu pembuatan: ${now}\n`;
    txt += sep + '\n';

    return txt;
  }

  // Unduh laporan dalam format yang dipilih
  downloadReport(format) {
    if (!this.result) return;

    const r = this.result;
    const filename = `verifikasi-odeh-yallop-${r.date}`;
    const now = new Date().toISOString();

    let content, mimeType, ext;

    if (format === 'json') {
      const reportData = {
        generated_at: now,
        date: r.date,
        is_evening: r.is_evening,
        conjunction_jd: r.conjunction_jd,
        summary: {
          odeh_matches: r.odeh_matches,
          yallop_matches: r.yallop_matches,
          total_locations: r.total_locations,
          odeh_match_pct: r.odeh_match_pct,
          yallop_match_pct: r.yallop_match_pct,
        },
        methodology: {
          odeh_map: 'Best Time = Sunset + 4/9 × LagTime',
          odeh_menu: 'Sunset (Matahari Terbenam)',
          yallop_map: 'Best Time',
          yallop_menu: 'Best Time',
        },
        findings: this.analyzeFindings(r),
        locations: r.locations,
      };
      content = JSON.stringify(reportData, null, 2);
      mimeType = 'application/json';
      ext = 'json';
    } else {
      content = this.generateReportText(r);
      mimeType = 'text/plain;charset=utf-8';
      ext = 'txt';
    }

    // Coba ekspor via Tauri (jika tersedia), fallback ke download browser
    if (window.__TAURI__) {
      import('@tauri-apps/plugin-dialog').then(({ save }) =>
        import('@tauri-apps/plugin-fs').then(({ writeTextFile }) => {
          save({
            filters: [{ name: ext.toUpperCase(), extensions: [ext] }],
            defaultPath: `${filename}.${ext}`,
          }).then(filePath => {
            if (filePath) {
              writeTextFile(filePath, content).then(() => {
                console.log(`Laporan disimpan ke: ${filePath}`);
              });
            }
          });
        })
      ).catch(() => this._browserDownload(content, `${filename}.${ext}`, mimeType));
    } else {
      this._browserDownload(content, `${filename}.${ext}`, mimeType);
    }
  }

  _browserDownload(content, filename, mimeType) {
    const blob = new Blob([content], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
  }
}

// Daftarkan custom element
customElements.define('odeh-yallop-verification-panel', OdehYallopVerificationPanel);
