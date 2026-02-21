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
          display: flex;
          align-items: center;
          justify-content: center;
          margin-bottom: 8px;
          height: 48px;
        }

        .engine-btn-icon svg {
          width: 32px;
          height: 32px;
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
            <span class="engine-btn-icon"><svg fill="currentColor" viewBox="0 0 20 20"><path d="M17.293 13.293A8 8 0 016.707 2.707a8.001 8.001 0 1010.586 10.586z"/></svg></span>
            <span class="engine-btn-label">${i18n.t("engine.classic.name", "Classic (Jean Meeus)")}</span>
          </button>

          <button
            class="engine-btn ${this._engineType === "modern" ? "active" : ""}"
            data-engine="modern"
            role="radio"
            aria-checked="${this._engineType === "modern"}"
          >
            <span class="engine-btn-icon"><svg fill="currentColor" viewBox="0 0 20 20"><path d="M10.894 2.553a1 1 0 00-1.788 0l-7 14a1 1 0 001.169 1.409l5-1.429A1 1 0 009 15.571V11a1 1 0 112 0v4.571a1 1 0 00.725.962l5 1.428a1 1 0 001.17-1.408l-7-14z"/></svg></span>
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
