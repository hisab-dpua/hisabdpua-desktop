// Engine Selector Component
// Allows users to switch between Classic (Meeus) and Modern (Astronomy-Engine) calculation engines

import { i18n } from "../services/i18n.js";
import { dataStore } from "../services/DataStore.js";

export class EngineSelector extends HTMLElement {
  constructor() {
    super();
    this.attachShadow({ mode: "open" });
    this._engineType = "meeus"; // Default to classic
  }

  connectedCallback() {
    // Load saved preference
    const savedEngine = localStorage.getItem("engine-type") || "meeus";
    this._engineType = savedEngine;

    this.render();
    this.setupEventListeners();
    this.setupStoreListener();
  }

  get engineType() {
    return this._engineType;
  }

  set engineType(value) {
    this._engineType = value;
    this.updateSelection();
    this.persistPreference(value);
  }

  persistPreference(engine) {
    localStorage.setItem("engine-type", engine);
    // Update DataStore
    dataStore.setEngineType(engine);
    // Dispatch custom event for other components
    this.dispatchEvent(
      new CustomEvent("engine-changed", {
        detail: { engineType: engine },
        bubbles: true,
        composed: true,
      }),
    );
  }

  setupStoreListener() {
    // Subscribe to engine changes from store
    dataStore.subscribe("engine-changed", (engineType) => {
      this._engineType = engineType;
      this.updateSelection();
    });
  }

  updateSelection() {
    const shadow = this.shadowRoot;
    if (!shadow) return;

    const buttons = shadow.querySelectorAll(".engine-btn");
    buttons.forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.engine === this._engineType);
    });

    // Update description
    const descEl = shadow.querySelector(".engine-description");
    if (descEl) {
      descEl.textContent = this.getEngineDescription(this._engineType);
    }

    // Update specs
    this.updateSpecs();
  }

  getEngineDescription(engine) {
    const descriptions = {
      meeus: i18n.t(
        "engine.classic.description",
        "Traditional falak algorithms following international standards",
      ),
      modern: i18n.t(
        "engine.modern.description",
        "NASA/JPL-level precision for scientific analysis",
      ),
    };
    return descriptions[engine] || descriptions.meeus;
  }

  getEngineSpecs(engine) {
    return {
      accuracy:
        engine === "meeus"
          ? i18n.t("engine.classic.accuracy", "High (International Standard)")
          : i18n.t("engine.modern.accuracy", "Very High (NASA/JPL Data)"),
      speed:
        engine === "meeus"
          ? i18n.t("engine.classic.speed", "Very Fast (Native Rust)")
          : i18n.t("engine.modern.speed", "Fast (Hybrid C/Rust)"),
    };
  }

  updateSpecs() {
    const shadow = this.shadowRoot;
    const specs = this.getEngineSpecs(this._engineType);

    const accuracyEl = shadow.querySelector(".spec-accuracy .spec-value");
    const speedEl = shadow.querySelector(".spec-speed .spec-value");

    if (accuracyEl) accuracyEl.textContent = specs.accuracy;
    if (speedEl) speedEl.textContent = specs.speed;
  }

  setupEventListeners() {
    const shadow = this.shadowRoot;
    const buttons = shadow.querySelectorAll(".engine-btn");

    buttons.forEach((btn) => {
      btn.addEventListener("click", () => {
        const engine = btn.dataset.engine;
        this.engineType = engine;
      });
    });

    // Compare engines button
    const compareBtn = shadow.querySelector("#compare-engines-btn");
    if (compareBtn) {
      compareBtn.addEventListener("click", () => {
        // Dispatch event to show comparison overlay
        window.dispatchEvent(
          new CustomEvent("show-engine-comparison", {
            bubbles: true,
            composed: true,
          }),
        );
      });
    }

    // Listen for language changes
    window.addEventListener("language-changed", () => {
      this.render();
      this.setupEventListeners();
    });
  }

  render() {
    const currentLang = i18n.getLanguage();
    const isRTL = i18n.isRTL();

    this.shadowRoot.innerHTML = `
      <style>
        :host {
          display: block;
          font-family: inherit;
        }

        .engine-selector {
          background: var(--card-bg, #fff);
          border-radius: 12px;
          padding: 16px;
          box-shadow: 0 2px 8px rgba(0,0,0,0.1);
        }

        .engine-label {
          display: block;
          font-size: 14px;
          font-weight: 600;
          color: var(--text-secondary, #666);
          margin-bottom: 12px;
        }

        .engine-buttons {
          display: flex;
          gap: 8px;
          flex-direction: ${isRTL ? "row-reverse" : "row"};
        }

        .engine-btn {
          flex: 1;
          padding: 12px 16px;
          border: 2px solid var(--border-color, #e0e0e0);
          background: var(--bg-secondary, #f5f5f5);
          border-radius: 8px;
          cursor: pointer;
          transition: all 0.2s ease;
          text-align: center;
        }

        .engine-btn:hover {
          border-color: var(--primary-color, #1976d2);
          background: var(--bg-hover, #e3f2fd);
        }

        .engine-btn.active {
          border-color: var(--primary-color, #1976d2);
          background: var(--primary-light, #e3f2fd);
        }

        .engine-btn-icon {
          font-size: 24px;
          display: block;
          margin-bottom: 4px;
        }

        .engine-btn-label {
          font-size: 14px;
          font-weight: 600;
          color: var(--text-primary, #333);
        }

        .engine-description {
          margin-top: 12px;
          font-size: 13px;
          color: var(--text-secondary, #666);
          line-height: 1.5;
        }

        .engine-specs {
          display: flex;
          gap: 16px;
          margin-top: 12px;
          padding-top: 12px;
          border-top: 1px solid var(--border-color, #e0e0e0);
        }

        .spec-item {
          display: flex;
          flex-direction: column;
          gap: 2px;
        }

        .spec-label {
          font-size: 11px;
          color: var(--text-muted, #999);
          text-transform: uppercase;
          letter-spacing: 0.5px;
        }

        .spec-value {
          font-size: 13px;
          font-weight: 600;
          color: var(--text-primary, #333);
        }

        /* Compare button */
        .compare-btn {
          display: block;
          width: 100%;
          margin-top: 12px;
          padding: 10px 16px;
          border: 1px solid var(--border-color, #e0e0e0);
          background: var(--bg-secondary, #f5f5f5);
          border-radius: 8px;
          cursor: pointer;
          font-size: 13px;
          font-weight: 500;
          color: var(--text-secondary, #666);
          transition: all 0.2s ease;
          text-align: center;
        }

        .compare-btn:hover {
          background: var(--primary-light, #e3f2fd);
          border-color: var(--primary-color, #1976d2);
          color: var(--primary-color, #1976d2);
        }

        /* Info tooltip icon */
        .info-icon {
          display: inline-block;
          width: 16px;
          height: 16px;
          border-radius: 50%;
          background: var(--info-bg, #e0e0e0);
          color: var(--text-secondary, #666);
          font-size: 11px;
          line-height: 16px;
          text-align: center;
          cursor: help;
          margin-left: ${isRTL ? "0" : "4px"};
          margin-right: ${isRTL ? "4px" : "0"};
        }

        /* Loading state */
        .engine-btn.loading {
          opacity: 0.6;
          pointer-events: none;
        }

        /* RTL Support */
        :host([dir="rtl"]) .engine-buttons {
          flex-direction: row-reverse;
        }
      </style>

      <div class="engine-selector">
        <label class="engine-label">
          ${i18n.t("engine.label", "Calculation Engine")}
          <span class="info-icon" title="${i18n.t("engine.tooltip.title", "Engine Information")}">?</span>
        </label>
        
        <div class="engine-buttons" role="radiogroup" aria-label="${i18n.t("engine.label", "Calculation Engine")}">
          <button 
            class="engine-btn ${this._engineType === "meeus" ? "active" : ""}" 
            data-engine="meeus"
            role="radio"
            aria-checked="${this._engineType === "meeus"}"
          >
            <span class="engine-btn-icon"><svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M21.64,13a1,1,0,0,0-1.05-.14,8.05,8.05,0,0,1-3.37.73A8.15,8.15,0,0,1,9.08,5.49a8.59,8.59,0,0,1,.25-2A1,1,0,0,0,8,2.36,10.14,10.14,0,1,0,22,14.05,1,1,0,0,0,21.64,13Z"/></svg></span>
            <span class="engine-btn-label">${i18n.t("engine.classic.name", "Classic (Jean Meeus)")}</span>
          </button>
          
          <button 
            class="engine-btn ${this._engineType === "modern" ? "active" : ""}" 
            data-engine="modern"
            role="radio"
            aria-checked="${this._engineType === "modern"}"
          >
            <span class="engine-btn-icon"><svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M13.13,22.19L11.5,18.36C13.07,17.78 14.54,17 15.9,16.09L13.13,22.19M5.64,12.5L1.81,10.87L7.91,8.1C7,9.46 6.22,10.93 5.64,12.5M19.22,4C19.5,4 19.75,4 19.96,4.05C20.13,5.44 19.94,8.3 16.66,11.58C14.96,13.29 12.93,14.6 10.65,15.47L8.5,13.37C9.42,11.06 10.73,9.03 12.42,7.34C15.18,4.58 17.64,4 19.22,4M19.22,2C17.24,2 14.24,2.69 11,5.93C8.81,8.12 7.5,10.53 6.65,12.64C6.37,13.39 6.56,14.21 7.11,14.77L9.24,16.89C9.79,17.45 10.61,17.63 11.36,17.35C13.5,16.53 15.88,15.19 18.07,13C23.73,7.34 21.61,2.39 21.61,2.39S20.7,2 19.22,2M14.54,9.46C13.76,8.68 13.76,7.41 14.54,6.63C15.32,5.85 16.59,5.85 17.37,6.63C18.14,7.41 18.14,8.68 17.37,9.46C16.59,10.24 15.32,10.24 14.54,9.46M8.88,16.53L7.47,15.12L8.88,16.53M6.24,22L9.88,18.36C9.54,18.27 9.21,18.12 8.91,17.91L4.83,22H6.24M2,22H3.41L8.18,17.24L6.76,15.83L2,20.59V22M2,19.17L6.09,15.09C5.88,14.79 5.73,14.47 5.64,14.12L2,17.76V19.17Z" /></svg></span>
            <span class="engine-btn-label">${i18n.t("engine.modern.name", "Modern (Astronomy-Engine)")}</span>
          </button>
        </div>

        <div class="engine-description">
          ${this.getEngineDescription(this._engineType)}
        </div>

        <div class="engine-specs">
          <div class="spec-item spec-accuracy">
            <span class="spec-label">${i18n.t("engine.accuracy", "Accuracy")}</span>
            <span class="spec-value">${this.getEngineSpecs(this._engineType).accuracy}</span>
          </div>
          <div class="spec-item spec-speed">
            <span class="spec-label">${i18n.t("engine.speed", "Speed")}</span>
            <span class="spec-value">${this.getEngineSpecs(this._engineType).speed}</span>
          </div>
        </div>

        <button class="compare-btn" id="compare-engines-btn">
          ⚖️ ${i18n.t("engine.compare", "Compare Engines")}
        </button>
      </div>
    `;
  }
}

// Register the custom element
customElements.define("engine-selector", EngineSelector);

// Export for use in other modules
export function getEngineType() {
  return localStorage.getItem("engine-type") || "meeus";
}

export function setEngineType(engine) {
  localStorage.setItem("engine-type", engine);
  // Dispatch event for all EngineSelector instances
  window.dispatchEvent(
    new CustomEvent("engine-changed", {
      detail: { engineType: engine },
      bubbles: true,
    }),
  );
}
