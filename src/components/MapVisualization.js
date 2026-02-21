import { i18n } from "../services/i18n.js";
import { HilalAPI } from "../services/api.js";
import worldMapUrl from "../assets/world-map.png";

export class MapVisualization extends HTMLElement {
  constructor() {
    super();
    this.api = new HilalAPI();
    this.i18n = i18n;
    this.currentMapType = "NewCrescent"; // Alignment with Rust enum
    this._currentCriteria = "ODEH";
    this.isLoading = false;
    // Zoom and Pan State
    this.zoom = 1;
    this.offsetX = 0;
    this.offsetY = 0;
    this.isDragging = false;
    this.lastMouseX = 0;
    this.lastMouseY = 0;
    this.showVisibility = true;
    this.showAgeLines = true;
    this.showAltLines = true;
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
    this.updateLegend();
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
                        <svg class="w-4 h-4 inline-block mr-1" fill="currentColor" viewBox="0 0 24 24"><path d="M21.64,13a1,1,0,0,0-1.05-.14,8.05,8.05,0,0,1-3.37.73A8.15,8.15,0,0,1,9.08,5.49a8.59,8.59,0,0,1,.25-2A1,1,0,0,0,8,2.36,10.14,10.14,0,1,0,22,14.05,1,1,0,0,0,21.64,13Z"/></svg>
                        ${this.t("map.new", "New")}
                      </button>
                      <button id="btn-old-crescent" class="join-item btn btn-sm h-10 rounded-lg px-6 ${this.currentMapType === "OldCrescent" ? "btn-primary !text-primary-content font-bold" : "btn-ghost opacity-70"}">
                        <svg class="w-4 h-4 inline-block mr-1" fill="currentColor" viewBox="0 0 24 24"><path d="M12,2A10,10,0,0,0,4.65,18.76h0A10,10,0,0,0,18.76,4.65,10,10,0,0,0,12,2Zm0,18a8,8,0,0,1-8-8,8,8,0,0,1,.88-3.66,12.07,12.07,0,0,0,8.4,3.47,12.36,12.36,0,0,0,3.66-.55A8,8,0,0,1,12,20Z"/></svg>
                        ${this.t("map.old", "Old")}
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
                      <span id="btn-icon"><svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M13.13,22.19L11.5,18.36C13.07,17.78 14.54,17 15.9,16.09L13.13,22.19M5.64,12.5L1.81,10.87L7.91,8.1C7,9.46 6.22,10.93 5.64,12.5M19.22,4C19.5,4 19.75,4 19.96,4.05C20.13,5.44 19.94,8.3 16.66,11.58C14.96,13.29 12.93,14.6 10.65,15.47L8.5,13.37C9.42,11.06 10.73,9.03 12.42,7.34C15.18,4.58 17.64,4 19.22,4M19.22,2C17.24,2 14.24,2.69 11,5.93C8.81,8.12 7.5,10.53 6.65,12.64C6.37,13.39 6.56,14.21 7.11,14.77L9.24,16.89C9.79,17.45 10.61,17.63 11.36,17.35C13.5,16.53 15.88,15.19 18.07,13C23.73,7.34 21.61,2.39 21.61,2.39S20.7,2 19.22,2M14.54,9.46C13.76,8.68 13.76,7.41 14.54,6.63C15.32,5.85 16.59,5.85 17.37,6.63C18.14,7.41 18.14,8.68 17.37,9.46C16.59,10.24 15.32,10.24 14.54,9.46M8.88,16.53L7.47,15.12L8.88,16.53M6.24,22L9.88,18.36C9.54,18.27 9.21,18.12 8.91,17.91L4.83,22H6.24M2,22H3.41L8.18,17.24L6.76,15.83L2,20.59V22M2,19.17L6.09,15.09C5.88,14.79 5.73,14.47 5.64,14.12L2,17.76V19.17Z" /></svg></span>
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
            <div class="bg-base-200/50 px-6 py-3 border-b border-white/5 flex justify-between items-center z-50">
              <span class="text-[10px] font-black uppercase tracking-[0.2em] opacity-40">Map Result</span>
                  <div class="flex gap-2 items-center">
                     <!-- Display Layers Selector -->
                     <div class="dropdown dropdown-end">
                       <label tabindex="0" class="btn btn-ghost btn-xs h-8 px-3 border border-white/10" title="Display Settings">
                         <span>👁️</span> Display
                       </label>
                       <ul tabindex="0" class="dropdown-content z-[100] menu p-4 shadow-2xl bg-base-300 rounded-xl border border-white/10 w-56 mt-2 gap-2">
                         <li class="menu-title opacity-50 uppercase text-[10px] tracking-widest p-0 mb-1">Layer Visibility</li>
                         <li>
                           <label class="label cursor-pointer p-0 py-1 hover:bg-transparent">
                             <span class="label-text text-xs uppercase font-bold opacity-80">Visibility Zones</span> 
                             <input type="checkbox" id="toggle-visibility" class="toggle toggle-primary toggle-sm" ${this.showVisibility ? "checked" : ""} />
                           </label>
                         </li>
                         <li>
                           <label class="label cursor-pointer p-0 py-1 hover:bg-transparent">
                             <span class="label-text text-xs uppercase font-bold opacity-80">Moon Age Lines</span> 
                             <input type="checkbox" id="toggle-age" class="toggle toggle-primary toggle-sm" ${this.showAgeLines ? "checked" : ""} />
                           </label>
                         </li>
                         <li>
                           <label class="label cursor-pointer p-0 py-1 hover:bg-transparent">
                             <span class="label-text text-xs uppercase font-bold opacity-80">Alt. Contours</span> 
                             <input type="checkbox" id="toggle-alt" class="toggle toggle-primary toggle-sm" ${this.showAltLines ? "checked" : ""} />
                           </label>
                         </li>
                       </ul>
                     </div>

                     <div class="join bg-base-300/50 p-0.5 rounded-lg border border-white/10">
                       <button id="btn-zoom-in" class="join-item btn btn-ghost btn-xs h-8 px-3" title="Zoom In">+</button>
                       <button id="btn-zoom-reset" class="join-item btn btn-ghost btn-xs h-8 px-3" title="Reset">⟲</button>
                       <button id="btn-zoom-out" class="join-item btn btn-ghost btn-xs h-8 px-3" title="Zoom Out">-</button>
                     </div>
                     <button id="btn-save-map" class="btn btn-primary btn-xs h-8 px-4 gap-2 shadow-lg shadow-primary/20">
                        <span>💾</span>
                        <span>${this.t("map.save", "Save as Image")}</span>
                     </button>
                  </div>
            </div>
            
            <div class="card-body p-0 relative flex-grow overflow-hidden cursor-grab active:cursor-grabbing" id="map-interaction-area" style="background-color: #f9fafb;">
                <!-- Proportional Container (1440:720) -->
                <div class="map-main-area relative w-full h-full flex items-center justify-center overflow-hidden p-4">
                   <div class="relative shadow-2xl border border-white/10 rounded-lg overflow-hidden transition-transform duration-75 ease-out"
                        id="map-proportional-wrapper"
                        style="width: 100%; max-width: 100%; min-height: 500px; aspect-ratio: 1440 / 720; transform: scale(${this.zoom}) translate(${this.offsetX}px, ${this.offsetY}px); transform-origin: center;">
                      <div id="map-image-container" class="absolute inset-0 flex items-center justify-center" style="background-color: #f9fafb;">
                        <!-- Layer 1: Visibility Overlay (Fill - Bottom) -->
                        <img id="visibility-overlay" class="absolute inset-0 w-full h-full object-contain pointer-events-none transition-opacity duration-500 opacity-0 z-0 ${this.showVisibility ? "block" : "hidden"}" style="opacity: 0.5;" />

                        <!-- Layer 2: World Map Baseline (Outlines - Middle) -->
                        <img src="${worldMapUrl}" alt="World Map" class="absolute inset-0 w-full h-full object-contain pointer-events-none z-10" />
                        
                        <!-- Layer 3: Moon Age Lines -->
                        <img id="age-overlay" class="absolute inset-0 w-full h-full object-contain pointer-events-none transition-opacity duration-500 opacity-0 z-21 ${this.showAgeLines ? "block" : "hidden"}" />

                        <!-- Layer 4: Altitude Contours -->
                        <img id="alt-overlay" class="absolute inset-0 w-full h-full object-contain pointer-events-none transition-opacity duration-500 opacity-0 z-22 ${this.showAltLines ? "block" : "hidden"}" />

                        <!-- Layer 5: Labels & Markers Overlay (Foreground - Top) -->
                        <img id="lines-overlay" class="absolute inset-0 w-full h-full object-contain pointer-events-none transition-opacity duration-500 opacity-0 z-25" />
                        <!-- Loading Indicator Overlay -->
                        <div id="map-overlay-loader" class="absolute inset-0 bg-base-300/60 backdrop-blur-sm flex flex-col items-center justify-center gap-4 opacity-0 pointer-events-none transition-opacity z-30">
                          <span class="loading loading-ring loading-lg text-primary"></span>
                          <span class="text-sm font-medium animate-pulse">${this.t("map.generating", "Calculating Global Visibility...")}</span>
                        </div>
                    </div>
                 </div>
              </div>
              
              <!-- Map Metadata Overlay (Fixed outside zoom) -->
              <div id="map-metadata" class="absolute bottom-6 left-6 p-4 bg-base-300/90 backdrop-blur-md rounded-xl border border-white/10 shadow-2xl transition-all translate-y-20 opacity-0 z-40 max-w-xs pointer-events-none">
                <div class="text-[10px] uppercase tracking-widest text-primary font-bold mb-2">Sighting Info</div>
                <div id="earliest-info" class="text-xs space-y-1">
                  <p class="opacity-70">Calculating metadata...</p>
                </div>
              </div>

              <!-- Zoom Indicator -->
              <div class="absolute top-6 right-6 px-3 py-1 bg-black/60 backdrop-blur-md rounded-full text-[10px] font-bold text-white/50 border border-white/10 z-40 pointer-events-none">
                ${(this.zoom * 100).toFixed(0)}%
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
      this.updateLegend();
      this.dispatchEvent(
        new CustomEvent("criteria-changed", {
          detail: { criteria: e.target.value },
          bubbles: true,
        }),
      );
    });

    // Zoom and Pan Handlers
    const interactionArea = this.querySelector("#map-interaction-area");
    const btnZoomIn = this.querySelector("#btn-zoom-in");
    const btnZoomOut = this.querySelector("#btn-zoom-out");
    const btnZoomReset = this.querySelector("#btn-zoom-reset");
    const btnSaveMap = this.querySelector("#btn-save-map");

    btnZoomIn?.addEventListener("click", () => this.adjustZoom(0.2));
    btnZoomOut?.addEventListener("click", () => this.adjustZoom(-0.2));
    btnZoomReset?.addEventListener("click", () => this.resetZoom());
    btnSaveMap?.addEventListener("click", () => this.handleSaveImage());

    // Toggle Layer events
    this.querySelector("#toggle-visibility")?.addEventListener(
      "change",
      (e) => {
        this.showVisibility = e.target.checked;
        const el = this.querySelector("#visibility-overlay");
        if (this.showVisibility) {
          el.classList.remove("hidden");
          el.classList.add("block");
        } else {
          el.classList.remove("block");
          el.classList.add("hidden");
        }
      },
    );

    this.querySelector("#toggle-age")?.addEventListener("change", (e) => {
      this.showAgeLines = e.target.checked;
      const el = this.querySelector("#age-overlay");
      if (this.showAgeLines) {
        el.classList.remove("hidden");
        el.classList.add("block");
      } else {
        el.classList.remove("block");
        el.classList.add("hidden");
      }
    });

    this.querySelector("#toggle-alt")?.addEventListener("change", (e) => {
      this.showAltLines = e.target.checked;
      const el = this.querySelector("#alt-overlay");
      if (this.showAltLines) {
        el.classList.remove("hidden");
        el.classList.add("block");
      } else {
        el.classList.remove("block");
        el.classList.add("hidden");
      }
    });

    interactionArea?.addEventListener(
      "wheel",
      (e) => {
        e.preventDefault();
        const delta = e.deltaY > 0 ? -0.1 : 0.1;
        this.adjustZoom(delta);
      },
      { passive: false },
    );

    interactionArea?.addEventListener("mousedown", (e) => {
      this.isDragging = true;
      this.lastMouseX = e.clientX;
      this.lastMouseY = e.clientY;
    });

    window.addEventListener("mousemove", (e) => {
      if (!this.isDragging) return;

      const dx = e.clientX - this.lastMouseX;
      const dy = e.clientY - this.lastMouseY;

      this.offsetX += dx / this.zoom;
      this.offsetY += dy / this.zoom;

      this.lastMouseX = e.clientX;
      this.lastMouseY = e.clientY;

      this.updateTransform();
    });

    window.addEventListener("mouseup", () => {
      this.isDragging = false;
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

  adjustZoom(delta) {
    const prevZoom = this.zoom;
    this.zoom = Math.min(Math.max(this.zoom + delta, 0.5), 10);
    this.updateTransform();

    // Update zoom percentage indicator
    const indicator = this.querySelector(".absolute.top-6.right-6");
    if (indicator) {
      indicator.textContent = `${(this.zoom * 100).toFixed(0)}%`;
    }
  }

  resetZoom() {
    this.zoom = 1;
    this.offsetX = 0;
    this.offsetY = 0;
    this.updateTransform();

    const indicator = this.querySelector(".absolute.top-6.right-6");
    if (indicator) {
      indicator.textContent = `100%`;
    }
  }

  updateTransform() {
    const wrapper = this.querySelector("#map-proportional-wrapper");
    if (wrapper) {
      wrapper.style.transform = `scale(${this.zoom}) translate(${this.offsetX}px, ${this.offsetY}px)`;
    }
  }

  async handleSaveImage() {
    const overlay = this.querySelector("#visibility-overlay");
    if (!overlay || !overlay.src || overlay.src === "") {
      alert(
        this.t("map.error_no_image", "Generate the map first before saving."),
      );
      return;
    }

    try {
      // Create off-screen canvas for composition
      const canvas = document.createElement("canvas");
      canvas.width = 1440;
      canvas.height = 720;
      const ctx = canvas.getContext("2d");

      // Load all images for composition
      const ageOverlay = this.querySelector("#age-overlay");
      const altOverlay = this.querySelector("#alt-overlay");
      const linesOverlay = this.querySelector("#lines-overlay");

      const imagesToLoad = [this.loadImage(worldMapUrl)];
      if (this.showVisibility) imagesToLoad.push(this.loadImage(overlay.src));
      if (this.showAgeLines && ageOverlay?.src)
        imagesToLoad.push(this.loadImage(ageOverlay.src));
      if (this.showAltLines && altOverlay?.src)
        imagesToLoad.push(this.loadImage(altOverlay.src));
      if (linesOverlay?.src)
        imagesToLoad.push(this.loadImage(linesOverlay.src));

      const loadedImages = await Promise.all(imagesToLoad);
      let imgIdx = 0;
      const bgImg = loadedImages[imgIdx++];

      let fillImg = this.showVisibility ? loadedImages[imgIdx++] : null;
      let ageImg =
        this.showAgeLines && ageOverlay?.src ? loadedImages[imgIdx++] : null;
      let altImg =
        this.showAltLines && altOverlay?.src ? loadedImages[imgIdx++] : null;
      let labelsImg = linesOverlay?.src ? loadedImages[imgIdx++] : null;

      // Draw composition (matching UI layering)
      // 1. Draw visibility fill at 50% opacity (Layer 1 - Bottom)
      if (fillImg) {
        ctx.globalAlpha = 0.5;
        ctx.drawImage(fillImg, 0, 0, 1440, 720);
      }

      // 2. Draw world map baseline at 100% opacity (Layer 2)
      ctx.globalAlpha = 1.0;
      ctx.drawImage(bgImg, 0, 0, 1440, 720);

      // 3. Draw moon age lines (Layer 3)
      if (ageImg) ctx.drawImage(ageImg, 0, 0, 1440, 720);

      // 4. Draw altitude contours (Layer 4)
      if (altImg) ctx.drawImage(altImg, 0, 0, 1440, 720);

      // 5. Draw static labels/markers (Layer 5 - Top)
      if (labelsImg) ctx.drawImage(labelsImg, 0, 0, 1440, 720);

      // Extract base64
      const dataUrl = canvas.toDataURL("image/png");
      const base64Data = dataUrl.split(",")[1];
      const binaryData = Uint8Array.from(atob(base64Data), (c) =>
        c.charCodeAt(0),
      );

      // Import Tauri plugins dynamically
      const { save } = await import("@tauri-apps/plugin-dialog");
      const { writeFile } = await import("@tauri-apps/plugin-fs");

      // Get filename based on current criteria and date
      const filename = `HilalMap_${this.currentCriteria}_${new Date().getTime()}.png`;

      // Open save dialog
      const filePath = await save({
        filters: [
          {
            name: "Image",
            extensions: ["png"],
          },
        ],
        defaultPath: filename,
      });

      if (filePath) {
        await writeFile(filePath, binaryData);
        console.log(`[MAP] Image saved to: ${filePath}`);
        alert(
          `${this.t("map.save_success", "Map saved successfully!")} (${filePath})`,
        );
      }
    } catch (error) {
      console.error("[MAP] Failed to save image:", error);
      const errorMsg =
        error.message ||
        (typeof error === "string" ? error : JSON.stringify(error));
      alert(
        `${this.t("map.save_error", "Failed to save map image.")} (${errorMsg})`,
      );
    }
  }

  loadImage(src) {
    return new Promise((resolve, reject) => {
      const img = new Image();
      img.onload = () => resolve(img);
      img.onerror = (e) => {
        console.error("Failed to load image:", src, e);
        reject(new Error("Failed to load image for composition"));
      };
      img.src = src;
    });
  }

  /**
   * Compatibility Methods for app.js
   */

  setCenter(lat, lon) {
    console.log(`[MAP] setCenter called: ${lat}, ${lon} (Marker removed)`);
    // Marker removed per user request
  }

  updateCurrentLocationMarker(location) {
    // Marker removed
  }

  async generateMap() {
    if (this.isLoading) return;

    const loader = this.querySelector("#map-overlay-loader");
    const spinner = this.querySelector("#map-loading-spinner");
    const fillOverlay = this.querySelector("#visibility-overlay");
    const ageOverlay = this.querySelector("#age-overlay");
    const altOverlay = this.querySelector("#alt-overlay");
    const linesOverlay = this.querySelector("#lines-overlay");
    const dateInput = this.querySelector("#map-date-input");

    try {
      this.isLoading = true;
      loader?.classList.remove("opacity-0", "pointer-events-none");
      loader?.classList.add("opacity-100");
      spinner?.classList.remove("hidden");
      fillOverlay?.classList.add("opacity-30");
      ageOverlay?.classList.add("opacity-30");
      altOverlay?.classList.add("opacity-30");
      linesOverlay?.classList.add("opacity-30");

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

      if (result.success && result.fill_image_data) {
        console.log("[MAP] Successfully received high-res overlays");

        fillOverlay.src = `data:image/png;base64,${result.fill_image_data}`;
        fillOverlay.classList.remove("opacity-0");
        fillOverlay.classList.add("opacity-100");

        if (ageOverlay) {
          ageOverlay.src = `data:image/png;base64,${result.age_image_data}`;
          ageOverlay.classList.remove("opacity-0");
          ageOverlay.classList.add("opacity-100");
        }

        if (altOverlay) {
          altOverlay.src = `data:image/png;base64,${result.alt_image_data}`;
          altOverlay.classList.remove("opacity-0");
          altOverlay.classList.add("opacity-100");
        }

        linesOverlay.src = `data:image/png;base64,${result.lines_image_data}`;
        linesOverlay.classList.remove("opacity-0");
        linesOverlay.classList.add("opacity-100");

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
      fillOverlay?.classList.remove("opacity-30");
      ageOverlay?.classList.remove("opacity-30");
      altOverlay?.classList.remove("opacity-30");
      linesOverlay?.classList.remove("opacity-30");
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

    let items = [];

    // Common technical categories
    const technicalItems = [
      { color: "rgb(106, 13, 173)", code: "G", label: "Pre-Conjunction" },
      { color: "rgb(255, 0, 0)", code: "I", label: "Moonset < Sunset" },
      { color: "rgb(181, 7, 87)", code: "J", label: "Combined G+I" },
    ];

    if (this.currentCriteria === "MABIMS") {
      items = [
        { color: "rgb(62, 255, 0)", code: "A", label: "Visible (Lulus)" },
        { color: "rgb(255, 255, 255)", code: "F", label: "Not Visible" },
        ...technicalItems,
      ];
    } else if (this.currentCriteria === "ODEH") {
      items = [
        { color: "rgb(62, 255, 0)", code: "A", label: "Visible (Naked Eye)" },
        { color: "rgb(158, 255, 0)", code: "C", label: "Visible (Opt. Aid)" },
        { color: "rgb(255, 0, 255)", code: "E", label: "Telescope Only" },
        { color: "rgb(255, 255, 255)", code: "F", label: "Not Visible" },
        ...technicalItems,
      ];
    } else if (this.currentCriteria === "TURKEY") {
      items = [
        { color: "rgb(62, 255, 0)", code: "A", label: "Visible (H≥5, E≥8)" },
        { color: "rgb(255, 255, 255)", code: "F", label: "Not Visible" },
        ...technicalItems,
      ];
    } else {
      // Default / Yallop
      items = [
        { color: "rgb(62, 255, 0)", code: "A", label: "Easily Visible" },
        { color: "rgb(109, 255, 62)", code: "B", label: "Perfect Conditions" },
        { color: "rgb(158, 255, 0)", code: "C", label: "Optical Aid" },
        { color: "rgb(250, 255, 0)", code: "D", label: "Optical Aid (Hard)" },
        { color: "rgb(255, 0, 255)", code: "E", label: "Telescope Only" },
        { color: "rgb(255, 255, 255)", code: "F", label: "Not Visible" },
        ...technicalItems,
      ];
    }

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
