// Engine Comparison Overlay Component
// Allows users to compare calculation results between Meeus and Modern engines

export class EngineComparisonOverlay extends HTMLElement {
  static get observedAttributes() {
    return ["visible", "meeus-data", "modern-data"];
  }

  constructor() {
    super();
    this.visible = false;
    this.meeusData = null;
    this.modernData = null;
  }

  connectedCallback() {
    this.render();
  }

  attributeChangedCallback(name, oldValue, newValue) {
    if (oldValue === newValue) return;

    switch (name) {
      case "visible":
        this.visible = newValue === "true";
        break;
      case "meeus-data":
        try {
          this.meeusData = JSON.parse(newValue);
        } catch (e) {
          this.meeusData = null;
        }
        break;
      case "modern-data":
        try {
          this.modernData = JSON.parse(newValue);
        } catch (e) {
          this.modernData = null;
        }
        break;
    }
    this.render();
  }

  // Set data programmatically
  setData(meeusData, modernData) {
    this.meeusData = meeusData;
    this.modernData = modernData;
    this.render();
  }

  show() {
    this.visible = true;
    this.setAttribute("visible", "true");
    this.render();
  }

  hide() {
    this.visible = false;
    this.setAttribute("visible", "false");
    this.render();
  }

  toggle() {
    if (this.visible) {
      this.hide();
    } else {
      this.show();
    }
  }

  render() {
    if (!this.visible) {
      this.innerHTML = "";
      return;
    }

    const hasData = this.meeusData && this.modernData;

    this.innerHTML = `
      <style>
        :host {
          position: fixed;
          top: 0;
          left: 0;
          right: 0;
          bottom: 0;
          z-index: 1000;
          display: ${this.visible ? "flex" : "none"};
          align-items: center;
          justify-content: center;
          font-family: system-ui, -apple-system, sans-serif;
        }
        
        .overlay-backdrop {
          position: absolute;
          top: 0;
          left: 0;
          right: 0;
          bottom: 0;
          background: rgba(0, 0, 0, 0.7);
          backdrop-filter: blur(4px);
        }
        
        .overlay-content {
          position: relative;
          width: 90%;
          max-width: 800px;
          max-height: 90vh;
          background: linear-gradient(135deg, #1e293b, #0f172a);
          border-radius: 20px;
          border: 1px solid rgba(255, 255, 255, 0.1);
          box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.5);
          overflow: hidden;
          animation: slideIn 0.3s ease-out;
        }
        
        @keyframes slideIn {
          from {
            opacity: 0;
            transform: translateY(20px) scale(0.95);
          }
          to {
            opacity: 1;
            transform: translateY(0) scale(1);
          }
        }
        
        .overlay-header {
          display: flex;
          align-items: center;
          justify-content: space-between;
          padding: 20px 24px;
          border-bottom: 1px solid rgba(255, 255, 255, 0.1);
        }
        
        .overlay-title {
          font-size: 20px;
          font-weight: 700;
          color: #fff;
          display: flex;
          align-items: center;
          gap: 12px;
        }
        
        .overlay-title-icon {
          width: 32px;
          height: 32px;
          background: linear-gradient(135deg, #f59e0b, #d97706);
          border-radius: 8px;
          display: flex;
          align-items: center;
          justify-content: center;
        }
        
        .close-button {
          width: 36px;
          height: 36px;
          border: none;
          background: rgba(255, 255, 255, 0.1);
          border-radius: 8px;
          color: #fff;
          cursor: pointer;
          display: flex;
          align-items: center;
          justify-content: center;
          transition: background 0.2s;
        }
        
        .close-button:hover {
          background: rgba(255, 255, 255, 0.2);
        }
        
        .overlay-body {
          padding: 24px;
          max-height: calc(90vh - 140px);
          overflow-y: auto;
        }
        
        .comparison-grid {
          display: grid;
          grid-template-columns: 1fr 1fr;
          gap: 20px;
        }
        
        @media (max-width: 640px) {
          .comparison-grid {
            grid-template-columns: 1fr;
          }
        }
        
        .engine-card {
          background: rgba(255, 255, 255, 0.05);
          border-radius: 12px;
          padding: 20px;
          border: 1px solid rgba(255, 255, 255, 0.1);
        }
        
        .engine-card.meeus {
          border-color: rgba(251, 191, 36, 0.3);
        }
        
        .engine-card.modern {
          border-color: rgba(96, 165, 250, 0.3);
        }
        
        .engine-header {
          display: flex;
          align-items: center;
          gap: 12px;
          margin-bottom: 16px;
        }
        
        .engine-icon {
          width: 40px;
          height: 40px;
          border-radius: 10px;
          display: flex;
          align-items: center;
          justify-content: center;
          font-size: 20px;
        }
        
        .engine-card.meeus .engine-icon {
          background: linear-gradient(135deg, #fbbf24, #d97706);
        }
        
        .engine-card.modern .engine-icon {
          background: linear-gradient(135deg, #60a5fa, #3b82f6);
        }
        
        .engine-name {
          font-size: 16px;
          font-weight: 600;
          color: #fff;
        }
        
        .engine-desc {
          font-size: 12px;
          color: rgba(255, 255, 255, 0.5);
        }
        
        .data-row {
          display: flex;
          justify-content: space-between;
          align-items: center;
          padding: 10px 0;
          border-bottom: 1px solid rgba(255, 255, 255, 0.05);
        }
        
        .data-row:last-child {
          border-bottom: none;
        }
        
        .data-label {
          font-size: 13px;
          color: rgba(255, 255, 255, 0.6);
        }
        
        .data-value {
          font-size: 14px;
          font-weight: 600;
          font-family: 'JetBrains Mono', monospace;
          color: #fff;
        }
        
        .data-value.highlight {
          color: #fbbf24;
        }
        
        .diff-indicator {
          display: inline-flex;
          align-items: center;
          gap: 4px;
          padding: 2px 8px;
          border-radius: 4px;
          font-size: 11px;
          font-weight: 500;
        }
        
        .diff-indicator.positive {
          background: rgba(34, 197, 94, 0.2);
          color: #4ade80;
        }
        
        .diff-indicator.negative {
          background: rgba(239, 68, 68, 0.2);
          color: #f87171;
        }
        
        .diff-indicator.neutral {
          background: rgba(255, 255, 255, 0.1);
          color: rgba(255, 255, 255, 0.6);
        }
        
        .no-data {
          text-align: center;
          padding: 40px;
          color: rgba(255, 255, 255, 0.5);
        }
        
        .no-data-icon {
          font-size: 48px;
          margin-bottom: 16px;
          opacity: 0.5;
        }
        
        .legend {
          margin-top: 20px;
          padding: 16px;
          background: rgba(255, 255, 255, 0.05);
          border-radius: 8px;
          font-size: 12px;
          color: rgba(255, 255, 255, 0.6);
        }
        
        .legend-title {
          font-weight: 600;
          color: rgba(255, 255, 255, 0.8);
          margin-bottom: 8px;
        }
      </style>
      
      <div class="overlay-backdrop" onclick="${this.hide.bind(this).toString()}"></div>
      
      <div class="overlay-content">
        <div class="overlay-header">
          <div class="overlay-title">
            <div class="overlay-title-icon">⚖</div>
            Engine Comparison
          </div>
          <button class="close-button" onclick="${this.hide.bind(this).toString()}">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6L6 18M6 6l12 12"/>
            </svg>
          </button>
        </div>
        
        <div class="overlay-body">
          ${hasData ? this.renderComparison() : this.renderNoData()}
        </div>
      </div>
    `;
  }

  renderNoData() {
    return `
      <div class="no-data">
        <div class="no-data-icon">📊</div>
        <p>Calculate with both engines to see comparison</p>
      </div>
    `;
  }

  renderComparison() {
    const meeus = this.meeusData;
    const modern = this.modernData;

    const renderRow = (
      label,
      meeusValue,
      modernValue,
      unit = "",
      format = (v) => v,
    ) => {
      const mVal = format(meeusValue);
      const moVal = format(modernValue);

      // Calculate difference
      let diff = "";
      let diffClass = "neutral";

      if (
        typeof meeusValue === "number" &&
        typeof modernValue === "number" &&
        meeusValue !== modernValue
      ) {
        const diffVal = modernValue - meeusValue;
        const absDiff = Math.abs(diffVal);

        if (absDiff > 0.0001) {
          diff = `${diffVal > 0 ? "+" : ""}${diffVal.toFixed(4)}${unit}`;
          diffClass = diffVal > 0 ? "positive" : "negative";
        }
      }

      return `
        <div class="data-row">
          <span class="data-label">${label}</span>
          <span class="data-value">${mVal}${unit}</span>
        </div>
      `;
    };

    return `
      <div class="comparison-grid">
        <div class="engine-card meeus">
          <div class="engine-header">
            <div class="engine-icon"><svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M21.64,13a1,1,0,0,0-1.05-.14,8.05,8.05,0,0,1-3.37.73A8.15,8.15,0,0,1,9.08,5.49a8.59,8.59,0,0,1,.25-2A1,1,0,0,0,8,2.36,10.14,10.14,0,1,0,22,14.05,1,1,0,0,0,21.64,13Z"/></svg></div>
            <div>
              <div class="engine-name">Meeus (Classic)</div>
              <div class="engine-desc">Jean Meeus Algorithm</div>
            </div>
          </div>
          
          ${this.renderDataRows(meeus, "meeus")}
        </div>
        
        <div class="engine-card modern">
          <div class="engine-header">
            <div class="engine-icon"><svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M13.13,22.19L11.5,18.36C13.07,17.78 14.54,17 15.9,16.09L13.13,22.19M5.64,12.5L1.81,10.87L7.91,8.1C7,9.46 6.22,10.93 5.64,12.5M19.22,4C19.5,4 19.75,4 19.96,4.05C20.13,5.44 19.94,8.3 16.66,11.58C14.96,13.29 12.93,14.6 10.65,15.47L8.5,13.37C9.42,11.06 10.73,9.03 12.42,7.34C15.18,4.58 17.64,4 19.22,4M19.22,2C17.24,2 14.24,2.69 11,5.93C8.81,8.12 7.5,10.53 6.65,12.64C6.37,13.39 6.56,14.21 7.11,14.77L9.24,16.89C9.79,17.45 10.61,17.63 11.36,17.35C13.5,16.53 15.88,15.19 18.07,13C23.73,7.34 21.61,2.39 21.61,2.39S20.7,2 19.22,2M14.54,9.46C13.76,8.68 13.76,7.41 14.54,6.63C15.32,5.85 16.59,5.85 17.37,6.63C18.14,7.41 18.14,8.68 17.37,9.46C16.59,10.24 15.32,10.24 14.54,9.46M8.88,16.53L7.47,15.12L8.88,16.53M6.24,22L9.88,18.36C9.54,18.27 9.21,18.12 8.91,17.91L4.83,22H6.24M2,22H3.41L8.18,17.24L6.76,15.83L2,20.59V22M2,19.17L6.09,15.09C5.88,14.79 5.73,14.47 5.64,14.12L2,17.76V19.17Z" /></svg></div>
            <div>
              <div class="engine-name">Modern (JPL)</div>
              <div class="engine-desc">Astronomy-Engine DE430</div>
            </div>
          </div>
          
          ${this.renderDataRows(modern, "modern")}
        </div>
      </div>
      
      <div class="legend">
        <div class="legend-title">About the comparison:</div>
        <p>The Meeus (Classic) engine uses Jean Meeus' algorithms for compatibility with the original VB6 application. The Modern engine uses JPL ephemeris for higher precision.</p>
      </div>
    `;
  }

  renderDataRows(data, type) {
    if (!data) return '<div class="no-data">No data available</div>';

    const rows = [];

    // Helper to format time
    const formatTime = (v) => {
      if (v === null || v === undefined || v === 999) return "N/A";
      const hours = Math.floor(v);
      const minutes = Math.floor((v - hours) * 60);
      const seconds = Math.floor(((v - hours) * 60 - minutes) * 60);
      return `${hours.toString().padStart(2, "0")}:${minutes.toString().padStart(2, "0")}:${seconds.toString().padStart(2, "0")}`;
    };

    // Sunset
    if (data.sunset !== undefined) {
      rows.push(`
        <div class="data-row">
          <span class="data-label">Sunset / Maghrib</span>
          <span class="data-value highlight">${formatTime(data.sunset)}</span>
        </div>
      `);
    }

    // Sunrise
    if (data.sunrise !== undefined) {
      rows.push(`
        <div class="data-row">
          <span class="data-label">Sunrise / Terbit</span>
          <span class="data-value">${formatTime(data.sunrise)}</span>
        </div>
      `);
    }

    // Moon phase
    if (data.moonPhase !== undefined) {
      rows.push(`
        <div class="data-row">
          <span class="data-label">Moon Phase</span>
          <span class="data-value">${(data.moonPhase * 100).toFixed(2)}%</span>
        </div>
      `);
    }

    // Moon age
    if (data.moonAge !== undefined) {
      rows.push(`
        <div class="data-row">
          <span class="data-label">Moon Age</span>
          <span class="data-value">${data.moonAge.toFixed(2)} hours</span>
        </div>
      `);
    }

    // Elongation
    if (data.elongation !== undefined) {
      rows.push(`
        <div class="data-row">
          <span class="data-label">Elongation</span>
          <span class="data-value">${data.elongation.toFixed(4)}°</span>
        </div>
      `);
    }

    // Altitude
    if (data.altitude !== undefined) {
      rows.push(`
        <div class="data-row">
          <span class="data-label">Moon Altitude</span>
          <span class="data-value">${data.altitude.toFixed(4)}°</span>
        </div>
      `);
    }

    // Azimuth
    if (data.azimuth !== undefined) {
      rows.push(`
        <div class="data-row">
          <span class="data-label">Moon Azimuth</span>
          <span class="data-value">${data.azimuth.toFixed(4)}°</span>
        </div>
      `);
    }

    // Delta T
    if (data.deltaT !== undefined) {
      rows.push(`
        <div class="data-row">
          <span class="data-label">Delta T</span>
          <span class="data-value">${data.deltaT.toFixed(2)}s</span>
        </div>
      `);
    }

    return rows.join("") || '<div class="no-data">No comparison data</div>';
  }
}

customElements.define("engine-comparison-overlay", EngineComparisonOverlay);
