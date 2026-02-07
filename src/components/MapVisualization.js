import { i18n } from "../services/i18n.js";
import { HilalAPI } from "../services/api.js";

export class MapVisualization extends HTMLElement {
  constructor() {
    super();
    this.api = new HilalAPI();
    this.i18n = i18n;
    this.currentMapType = "NewCrescent"; // Alignment with Rust enum
    this._currentCriteria = "ODEH";
    this.isLoading = false;
  }

  get currentCriteria() {
    return this._currentCriteria;
  }

  set currentCriteria(value) {
    if (this._currentCriteria === value) return;
    this._currentCriteria = value;
    const select = this.querySelector("#map-criteria-select");
    if (select) select.value = value;
    console.log(`[MAP] currentCriteria set to: ${value}`);
  }

  t(key, defaultValue = key) {
    return this.i18n?.t ? this.i18n.t(key, defaultValue) : defaultValue;
  }

  connectedCallback() {
    this.render();
    this.setupEventListeners();
  }

  render() {
    this.innerHTML = `
      <div class="map-visualization-container flex flex-col gap-6 p-6 h-full overflow-y-auto bg-base-300/30">
        <!-- Section 1: Control Card (Input) -->
        <section class="w-full">
          <div class="card glass-panel shadow-2xl border border-white/5">
            <div class="card-body p-6">
              <div class="flex flex-col gap-6">
                <!-- Header and Map Type Toggle -->
                <div class="flex flex-wrap items-center justify-between gap-4 pb-4 border-b border-white/5">
                  <div class="flex items-center gap-4">
                    <h2 class="text-xl font-bold flex items-center gap-3">
                      <span class="text-primary text-2xl animate-pulse-slow">🌍</span> 
                      <span class="tracking-tight bg-clip-text text-transparent bg-gradient-to-r from-white to-white/70">
                        ${this.t("map.title", "Global Visibility Map")}
                      </span>
                    </h2>
                  </div>
                  
                  <div class="flex items-center gap-3">
                    <span class="text-xs font-semibold uppercase tracking-widest opacity-40 mr-2">${this.t("map.type", "Display Type")}</span>
                    <div class="join bg-base-300/50 p-1 rounded-xl border border-white/10 shadow-inner">
                      <button id="btn-new-crescent" class="join-item btn btn-sm h-10 rounded-lg px-6 ${this.currentMapType === "NewCrescent" ? "btn-primary !text-primary-content font-bold" : "btn-ghost opacity-70"}">
                        🌙 ${this.t("map.new", "New")}
                      </button>
                      <button id="btn-old-crescent" class="join-item btn btn-sm h-10 rounded-lg px-6 ${this.currentMapType === "OldCrescent" ? "btn-primary !text-primary-content font-bold" : "btn-ghost opacity-70"}">
                        🌘 ${this.t("map.old", "Old")}
                      </button>
                    </div>
                  </div>
                </div>

                <!-- Row 2: Date, Criteria, and Action -->
                <div class="flex flex-wrap items-end gap-x-8 gap-y-6">
                  <div class="flex-grow max-w-2xl">
                    <hijri-date-input id="map-date-input"></hijri-date-input>
                  </div>

                  <div class="flex items-end gap-4 flex-wrap ml-auto">
                    <div class="form-control">
                      <label class="label py-1">
                        <span class="label-text-alt uppercase tracking-widest font-bold opacity-50">${this.t("map.criteria_label", "Calculation Criteria")}</span>
                      </label>
                      <select id="map-criteria-select" class="select select-bordered bg-base-300 w-full lg:w-56 h-12 shadow-inner border-white/5">
                        <option value="ODEH" ${this.currentCriteria === "ODEH" ? "selected" : ""}>Odeh (A-F)</option>
                        <option value="MABIMS" ${this.currentCriteria === "MABIMS" ? "selected" : ""}>MABIMS</option>
                        <option value="TURKEY" ${this.currentCriteria === "TURKEY" ? "selected" : ""}>Turkey</option>
                        <option value="YALLOP" ${this.currentCriteria === "YALLOP" ? "selected" : ""}>Yallop</option>
                      </select>
                    </div>
                    
                    <button id="btn-generate-map" class="btn btn-primary btn-lg h-12 min-h-[3rem] px-10 shadow-xl shadow-primary/30 gap-3 border-none hover:scale-[1.02] transition-transform active:scale-95">
                      <span class="loading loading-spinner loading-sm hidden" id="map-loading-spinner"></span>
                      <span id="btn-icon">🚀</span>
                      <span class="font-bold tracking-wide">${this.t("map.calculate", "Generate Map")}</span>
                    </button>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </section>

        <!-- Section 2: Map Result (Proportional) -->
        <section class="w-full flex-grow min-h-0">
          <div class="card glass-panel shadow-2xl border border-white/5 overflow-hidden flex flex-col h-full uppercase tracking-tighter">
            <div class="bg-base-200/50 px-6 py-3 border-b border-white/5 flex justify-between items-center">
              <span class="text-[10px] font-black uppercase tracking-[0.2em] opacity-40">Map Result</span>
              <div class="flex gap-2">
                 <button class="btn btn-ghost btn-xs">🔍 Zoom</button>
                 <button class="btn btn-ghost btn-xs">💾 Save</button>
              </div>
            </div>
            
            <div class="card-body p-0 relative flex-grow overflow-hidden bg-black/20">
                <!-- Proportional Container (4000:2156) -->
                <div class="map-main-area relative w-full h-full flex items-center justify-center overflow-auto p-4">
                   <div class="relative shadow-2xl border border-white/10 rounded-lg overflow-hidden" id="map-proportional-wrapper" style="width: 100%; max-width: 100%; min-height: 800px; aspect-ratio: 4000 / 2156;">
                      <div id="map-image-container" class="absolute inset-0 flex items-center justify-center bg-black/40">
                        <!-- Visibility Overlay (Now Bottom Layer) -->
                        <img id="visibility-overlay" class="absolute inset-0 w-full h-full object-contain pointer-events-none transition-opacity duration-500 opacity-0" />

                        <!-- Background Map (Now Top Overlay at 50% opacity for parity) -->
                        <img src="assets/world-map.png" alt="World Map" class="absolute inset-0 w-full h-full object-contain pointer-events-none opacity-50 z-10" />
                        
                        <!-- Current Location Marker -->
                        <div id="current-location-marker" class="absolute w-4 h-4 bg-red-500 rounded-full border-2 border-white shadow-xl pointer-events-none transition-all duration-300 opacity-0 z-20 -ml-2 -mt-2">
                           <div class="absolute inset-0 animate-ping bg-red-400 rounded-full opacity-75"></div>
                        </div>
                        
                        <!-- Loading Indicator Overlay -->
                        <div id="map-overlay-loader" class="absolute inset-0 bg-base-300/60 backdrop-blur-sm flex flex-col items-center justify-center gap-4 opacity-0 pointer-events-none transition-opacity z-30">
                          <span class="loading loading-ring loading-lg text-primary"></span>
                          <span class="text-sm font-medium animate-pulse">${this.t("map.generating", "Calculating Global Visibility...")}</span>
                        </div>
                    </div>
                 </div>
              </div>
              
              <!-- Map Metadata Overlay -->
              <div id="map-metadata" class="absolute bottom-6 left-6 p-4 bg-base-300/90 backdrop-blur-md rounded-xl border border-white/10 shadow-2xl transition-all translate-y-20 opacity-0 z-40 max-w-xs">
                <div class="text-[10px] uppercase tracking-widest text-primary font-bold mb-2">Sighting Info</div>
                <div id="earliest-info" class="text-xs space-y-1">
                  <p class="opacity-70">Calculating metadata...</p>
                </div>
              </div>
            </div>

            <!-- Legend Area -->
            <div class="map-legend bg-base-200/80 p-4 border-t border-white/5 overflow-x-auto">
              <div id="map-legend-list" class="flex items-center gap-4 min-w-max">
                <!-- Legend items injected via JS -->
              </div>
            </div>
          </div>
        </section>
      </div>
    `;

    this.updateLegend();
  }

  setupEventListeners() {
    const btnGenerate = this.querySelector("#btn-generate-map");
    const btnNew = this.querySelector("#btn-new-crescent");
    const btnOld = this.querySelector("#btn-old-crescent");
    const selectCriteria = this.querySelector("#map-criteria-select");

    btnGenerate?.addEventListener("click", () => this.generateMap());

    btnNew?.addEventListener("click", () => {
      this.currentMapType = "NewCrescent";
      this.updateUIStates();
      this.dispatchEvent(
        new CustomEvent("map-type-changed", {
          detail: { mapType: "NewCrescent" },
        }),
      );
    });

    btnOld?.addEventListener("click", () => {
      this.currentMapType = "OldCrescent";
      this.updateUIStates();
      this.dispatchEvent(
        new CustomEvent("map-type-changed", {
          detail: { mapType: "OldCrescent" },
        }),
      );
    });

    selectCriteria?.addEventListener("change", (e) => {
      this.currentCriteria = e.target.value;
      this.dispatchEvent(
        new CustomEvent("criteria-changed", {
          detail: { criteria: e.target.value },
          bubbles: true,
        }),
      );
    });

    // No longer listening to global date updates for independence
  }

  updateUIStates() {
    const btnNew = this.querySelector("#btn-new-crescent");
    const btnOld = this.querySelector("#btn-old-crescent");

    if (this.currentMapType === "NewCrescent") {
      btnNew?.classList.add("btn-primary");
      btnNew?.classList.remove("btn-ghost");
      btnOld?.classList.add("btn-ghost");
      btnOld?.classList.remove("btn-primary");
    } else {
      btnOld?.classList.add("btn-primary");
      btnOld?.classList.remove("btn-ghost");
      btnNew?.classList.add("btn-ghost");
      btnNew?.classList.remove("btn-primary");
    }
  }

  /**
   * Compatibility Methods for app.js
   */

  setCenter(lat, lon) {
    console.log(`[MAP] setCenter called: ${lat}, ${lon}`);
    this.updateCurrentLocationMarker({ latitude: lat, longitude: lon });
  }

  updateCurrentLocationMarker(location) {
    if (!location) return;
    console.log(
      `[MAP] Updating marker to: ${location.latitude}, ${location.longitude}`,
    );

    const marker = this.querySelector("#current-location-marker");
    if (!marker) return;

    // Mapping lat/lon to percentage position on the world map image
    // Longitude: -180 to 180 -> 0% to 100%
    const left = ((location.longitude + 180) / 360) * 100;

    // Latitude with 1.5x vertical stretch (matches backend MapRenderer)
    // top_percentage = 50 - (lat * 150 / 180)
    const top = 50 - (location.latitude * 150) / 180;

    marker.style.left = `${left}%`;
    marker.style.top = `${top}%`;
    marker.classList.remove("opacity-0");
    marker.classList.add("opacity-100");
  }

  async generateMap() {
    if (this.isLoading) return;

    const loader = this.querySelector("#map-overlay-loader");
    const spinner = this.querySelector("#map-loading-spinner");
    const overlay = this.querySelector("#visibility-overlay");
    const dateInput = this.querySelector("#map-date-input");

    try {
      this.isLoading = true;
      loader?.classList.remove("opacity-0", "pointer-events-none");
      loader?.classList.add("opacity-100");
      spinner?.classList.remove("hidden");
      overlay?.classList.add("opacity-30");

      // Get date from local hijri-date-input
      let date;
      if (dateInput.dateMode === "hijri") {
        // Force conversion to get accurate Gregorian date
        const gDate = await dateInput.convertHijriToGregorian();
        if (gDate) {
          date = new Date(gDate.year, gDate.month - 1, gDate.day);
        } else {
          throw new Error("Failed to convert Hijri date");
        }
      } else {
        date = dateInput.getGregorianDateForCalculation();
      }

      console.log(
        `[MAP] Triggering high-res calculation for ${date.toDateString()} (${this.currentCriteria})`,
      );

      const result = await this.api.generateMapImage({
        year: date.getFullYear(),
        month: date.getMonth() + 1,
        day: date.getDate(),
        criteria: this.currentCriteria,
        mapType: this.currentMapType,
        isEvening: this.currentMapType !== "OldCrescent", // Fixed: OldCrescent is morning
      });

      if (result.success && result.image_data) {
        console.log("[MAP] Successfully received high-res overlay");
        overlay.src = `data:image/png;base64,${result.image_data}`;
        overlay.classList.remove("opacity-0");
        overlay.classList.add("opacity-100");

        this.updateMetadata(result);
      } else {
        throw new Error(result.error || "Failed to generate map image");
      }
    } catch (error) {
      console.error("[MAP] Error generating overlay:", error);
    } finally {
      this.isLoading = false;
      loader?.classList.remove("opacity-100");
      loader?.classList.add("opacity-0", "pointer-events-none");
      spinner?.classList.add("hidden");
      overlay?.classList.remove("opacity-30");
    }
  }

  updateMetadata(result) {
    const metaContainer = this.querySelector("#map-metadata");
    const info = this.querySelector("#earliest-info");

    let items = [];
    if (
      result.earliest_latitude !== null &&
      result.earliest_longitude !== null
    ) {
      items.push(`
        <div class="flex flex-col">
          <span class="opacity-60 text-[10px] uppercase font-bold">Naked Eye (Earliest)</span>
          <span class="font-bold text-primary">${result.earliest_latitude.toFixed(2)}°, ${result.earliest_longitude.toFixed(2)}°</span>
        </div>
      `);
    }

    if (
      result.telescope_latitude !== null &&
      result.telescope_longitude !== null
    ) {
      items.push(`
        <div class="flex flex-col mt-2">
          <span class="opacity-60 text-[10px] uppercase font-bold">Telescope (Earliest)</span>
          <span class="font-bold text-secondary text-info">${result.telescope_latitude.toFixed(2)}°, ${result.telescope_longitude.toFixed(2)}°</span>
        </div>
      `);
    }

    if (items.length > 0) {
      info.innerHTML = items.join("");
      metaContainer?.classList.remove("opacity-0", "translate-y-20");
      metaContainer?.classList.add("opacity-100", "translate-y-0");
    } else {
      info.innerHTML =
        '<p class="opacity-50 text-center py-2">No visibility points found</p>';
    }
  }

  updateLegend() {
    const legendContainer = this.querySelector("#map-legend-list");
    if (!legendContainer) return;

    // Standard Palette (matches Rust color.rs)
    const items = [
      { color: "rgb(62, 255, 0)", code: "A", label: "Easily Visible" },
      { color: "rgb(109, 255, 62)", code: "B", label: "Perfect Conditions" },
      { color: "rgb(158, 255, 0)", code: "C", label: "Optical Aid" },
      { color: "rgb(250, 255, 0)", code: "D", label: "Optical Aid (Hard)" },
      { color: "rgb(255, 0, 255)", code: "E", label: "Telescope Only" },
      { color: "rgb(0, 0, 0)", code: "F", label: "Not Visible" },
      { color: "rgb(106, 13, 173)", code: "G", label: "Pre-Conjunction" },
      { color: "rgb(255, 0, 0)", code: "I", label: "Moonset < Sunset" },
      { color: "rgb(181, 7, 87)", code: "J", label: "Combined G+I" },
    ];

    legendContainer.innerHTML = items
      .map(
        (item) => `
      <div class="flex items-center gap-2 px-3 py-1.5 bg-base-100/30 rounded-lg border border-white/5">
        <div class="w-3 h-3 rounded-full shadow-sm" style="background-color: ${item.color}"></div>
        <div class="flex flex-col">
          <span class="text-[10px] font-bold leading-none">${item.code}</span>
          <span class="text-[9px] opacity-60 leading-tight">${item.label}</span>
        </div>
      </div>
    `,
      )
      .join("");
  }
}

customElements.define("map-visualization", MapVisualization);
