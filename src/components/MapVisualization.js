import L from 'leaflet';
import 'leaflet/dist/leaflet.css';
import { i18n } from '../services/i18n.js';

export class MapVisualization extends HTMLElement {
  constructor() {
    super();
    this.map = null;
    this.visibilityLayers = [];
    this.prayerTimeLayers = [];
    this.markers = [];
    this.i18n = i18n;
    this.currentMapType = 'new'; // 'new' for New Crescent, 'old' for Old Crescent

    // Bind methods
    this.handleMapClick = this.handleMapClick.bind(this);
    this.handleLocationSelect = this.handleLocationSelect.bind(this);
  }

  t(key, defaultValue = key) {
    if (this.i18n && this.i18n.t) {
      return this.i18n.t(key, defaultValue);
    }
    return defaultValue;
  }

  connectedCallback() {
    this.render();
    this.setupLanguageChangeListener();
  }

  setupLanguageChangeListener() {
    window.addEventListener('language-changed', () => {
      console.log('🔄 MapVisualization: Language changed, re-rendering');
      this.render();
    });
  }

  render() {
    // Clean up existing map properly before wiping innerHTML
    if (this.map) {
      try {
        this.map.off('click', this.handleMapClick);
        this.map.remove();
      } catch (e) {
        console.warn('⚠️ Error removing old map:', e);
      }
      this.map = null;
    }

    this.innerHTML = `
      <div class="map-visualization">
        <div id="map" class="map-container"></div>
        <div class="map-controls">
          <div class="map-control-group">
            <button id="clear-markers" title="${this.t('map.clearMarkers', 'Clear all markers')}">
              <svg viewBox="0 0 24 24" fill="currentColor" width="16" height="16">
                <path d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"/>
              </svg>
            </button>
            <button id="fit-bounds" title="${this.t('map.fitBounds', 'Fit to data')}">
              <svg viewBox="0 0 24 24" fill="currentColor" width="16" height="16">
                <path d="M12 2C8.13 2 5 5.13 5 9c0 5.25 7 13 7 13s7-7.75 7-13c0-3.87-3.13-7-7-7zm0 9.5c-1.38 0-2.5-1.12-2.5-2.5s1.12-2.5 2.5-2.5 2.5 1.12 2.5 2.5-1.12 2.5-2.5 2.5z"/>
              </svg>
            </button>
            <button id="save-map" title="${this.t('map.saveMap', 'Save map as image')}">
              <svg viewBox="0 0 24 24" fill="currentColor" width="16" height="16">
                <path d="M19 12v7H5v-7H3v7c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2v-7h-2zm-6 .67l2.59-2.58L17 11.5l-5 5-5-5 1.41-1.41L11 12.67V3h2z"/>
              </svg>
            </button>
          </div>
        </div>
         <div class="layer-controls" id="layer-controls" style="display: none;">
           <h4>${this.t('map.layers', 'Map Layers')}</h4>
           <div class="layer-item">
             <input type="checkbox" id="visibility-layer" class="layer-checkbox" checked>
             <label for="visibility-layer" class="layer-label">${this.t('map.visibilityZones', 'Visibility Zones')}</label>
           </div>
           <div class="layer-item">
             <input type="checkbox" id="prayer-layer" class="layer-checkbox" checked>
             <label for="prayer-layer" class="layer-label">${this.t('map.prayerTimes', 'Prayer Times')}</label>
           </div>
         </div>
         <div class="map-type-controls">
           <div class="map-type-toggle">
             <button id="map-type-new" class="map-type-btn active" title="${this.t('map.newCrescent', 'New Crescent (Awal Bulan)')}">
               🌙 ${this.t('map.new', 'New')}
             </button>
             <button id="map-type-old" class="map-type-btn" title="${this.t('map.oldCrescent', 'Old Crescent (Akhir Bulan)')}">
               🌘 ${this.t('map.old', 'Old')}
             </button>
           </div>
         </div>
      </div>
    `;

    // Delay map initialization to ensure DOM is ready and Leaflet is loaded
    setTimeout(() => {
      this.initMap();
      this.setupEventListeners();
    }, 100);
  }

  disconnectedCallback() {
    if (this.map) {
      // Clean up event listeners before removing map
      this.map.off('click', this.handleMapClick);
      this.map.remove();
      this.map = null;
    }
    // Clear all layer arrays to prevent memory leaks
    this.visibilityLayers = [];
    this.prayerTimeLayers = [];
    this.markers = [];
  }

  initMap() {
    // Leaflet is imported locally

    // Initialize Leaflet map
    const mapElement = this.querySelector('#map');
    if (!mapElement) {
      console.error('❌ Map element not found');
      return;
    }

    try {
      // Check if map container is already initialized
      if (this.map || mapElement._leaflet_id) {
        console.warn('⚠️ Map already initialized, skipping initMap');
        if (this.map) this.map.invalidateSize();
        return;
      }

      // Set default view to Jakarta/Indonesia
      // maxBounds restricts the map to a single world view (like an atlas)
      // preventing the map from repeating infinitely when zoomed out
      this.map = L.map(mapElement, {
        center: [-6.2, 106.816666],
        zoom: 5,
        zoomControl: true,
        attributionControl: true,
        maxBounds: [[-90, -180], [90, 180]], // Restrict to single world view
        maxBoundsViscosity: 1.0 // Prevent panning outside bounds
      });

      // Add OpenStreetMap tiles
      L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
        attribution: '© <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors',
        maxZoom: 18,
        minZoom: 2,
        noWrap: true // Prevent tile repetition
      }).addTo(this.map);

      // Add scale control
      L.control.scale({
        position: 'bottomleft',
        metric: true,
        imperial: false
      }).addTo(this.map);

      // Force map to refresh its size
      setTimeout(() => {
        if (this.map) {
          this.map.invalidateSize();
        }
      }, 200);

      console.log('✅ Map initialized successfully');
    } catch (error) {
      console.error('❌ Error initializing map:', error);
    }
  }

  setupEventListeners() {
    if (!this.map) return;

    // Map click handler
    this.map.on('click', this.handleMapClick);

    // Control button handlers
    const clearBtn = this.querySelector('#clear-markers');
    const fitBtn = this.querySelector('#fit-bounds');
    const saveBtn = this.querySelector('#save-map');
    const newCrescentBtn = this.querySelector('#map-type-new');
    const oldCrescentBtn = this.querySelector('#map-type-old');

    if (clearBtn) {
      clearBtn.addEventListener('click', () => this.clearMarkers());
    }

    if (fitBtn) {
      fitBtn.addEventListener('click', () => this.fitToData());
    }

    if (saveBtn) {
      saveBtn.addEventListener('click', () => this.saveMapAsImage());
    }

    if (newCrescentBtn) {
      newCrescentBtn.addEventListener('click', () => this.setMapType('new'));
    }

    if (oldCrescentBtn) {
      oldCrescentBtn.addEventListener('click', () => this.setMapType('old'));
    }
  }

  setMapType(type) {
    if (this.currentMapType === type) return;
    
    this.currentMapType = type;
    
    // Update button states
    const newBtn = this.querySelector('#map-type-new');
    const oldBtn = this.querySelector('#map-type-old');
    
    if (newBtn && oldBtn) {
      if (type === 'new') {
        newBtn.classList.add('active');
        oldBtn.classList.remove('active');
      } else {
        oldBtn.classList.add('active');
        newBtn.classList.remove('active');
      }
    }
    
    // Dispatch event to notify parent component
    this.dispatchEvent(new CustomEvent('map-type-changed', {
      detail: { mapType: type },
      bubbles: true
    }));
  }

  getMapType() {
    return this.currentMapType;
  }

  handleMapClick(event) {
    const { lat, lng } = event.latlng;

    // Create marker at clicked location
    const marker = L.marker([lat, lng]).addTo(this.map);

    // Add popup with coordinates (safe - no inline onclick)
    const popupContent = document.createElement('div');
    popupContent.innerHTML = `
      <b>${this.t('map.locationSelected', 'Location Selected')}</b><br>
      ${this.t('labels.latitude', 'Latitude')}: ${lat.toFixed(6)}<br>
      ${this.t('labels.longitude', 'Longitude')}: ${lng.toFixed(6)}<br>
      <button class="leaflet-popup-close-button btn btn-xs btn-primary mt-2">${this.t('labels.selectThisLocation', 'Select This Location')}</button>
    `;

    // Add event listener to button (safe approach)
    const selectBtn = popupContent.querySelector('.leaflet-popup-close-button');
    if (selectBtn) {
      selectBtn.addEventListener('click', () => {
        marker.closePopup();
      });
    }

    marker.bindPopup(popupContent).openPopup();

    // Store marker
    this.markers.push(marker);

    // Dispatch custom event
    this.dispatchEvent(new CustomEvent('location-selected', {
      detail: {
        location: {
          latitude: lat,
          longitude: lng,
          elevation: 0, // Default elevation
          timezone: this.calculateTimezone(lng)
        }
      },
      bubbles: true
    }));
  }

  handleLocationSelect() {
    // Handle location selection from popup
    console.log('📍 Location selected');
  }

  // Render visibility zones using specialized Canvas overlay for scientific fidelity
  // Render visibility zones using Asynchronous Time-Slicing (Chunked Rendering)
  async renderVisibilityZones(visibilityData) {
    console.log('🎨 Rendering high-fidelity visibility zones (Async):', visibilityData ? visibilityData.length : 0);
    
    // DEBUG: Log sample of visibility data
    if (visibilityData && visibilityData.length > 0) {
      console.log('📊 Sample visibility data (first 5 zones):');
      console.log('📋 First zone RAW object:', JSON.stringify(visibilityData[0], null, 2));
      console.log('📋 First zone KEYS:', Object.keys(visibilityData[0]));
      visibilityData.slice(0, 5).forEach((zone, i) => {
        console.log(`  Zone ${i}: level=${zone.visibility_level}, q=${zone.q_value?.toFixed(4)}, criteria=${zone.criteria}`);
      });

      // Count zones by level
      const levelCounts = {};
      visibilityData.forEach(z => {
        levelCounts[z.visibility_level] = (levelCounts[z.visibility_level] || 0) + 1;
      });
      console.log('📈 Zone level distribution:', levelCounts);
    }

    this.clearVisibilityLayers();

    if (!visibilityData || visibilityData.length === 0) return;

    // Standard Odeh Criterion Palette (matching ICOP/Accurate Times reference)
    // Level 1: Green (Zone A) - Easily visible with naked eye (q >= 5.65)
    // Level 2: Yellow (Zone B) - Visible under perfect conditions (2 <= q < 5.65)
    // Level 3: Orange (Zone C) - Need optical aid (-0.96 <= q < 2)
    // Level 4: Pink (Zone D) - Not visible (q < -0.96)
    // Level 5: Dark Red (Impossible) - Geometrically impossible sightings
    const colors = {
      1: { color: 'rgba(0, 170, 0, 0.5)', label: 'A: ' + this.t('map.easilyVisible', 'Easily Visible by Naked Eye') },
      2: { color: 'rgba(255, 255, 0, 0.5)', label: 'B: ' + this.t('map.perfectConditions', 'Visible under Perfect Conditions') },
      3: { color: 'rgba(255, 165, 0, 0.5)', label: 'C: ' + this.t('map.opticalAid', 'Need Optical Aid') },
      4: { color: 'rgba(255, 105, 180, 0.5)', label: 'D: ' + this.t('map.notVisible', 'Not Visible') },
      5: { color: 'rgba(139, 0, 0, 0.6)', label: '⊗: ' + this.t('map.impossible', 'Geometrically Impossible') }
    };

    // Use Canvas renderer to eliminate seams/gaps between segments
    // Padding ensures tiles render slightly outside viewport for smoothness during pan
    const canvasRenderer = L.canvas({ padding: 0.5 });
    const layerGroup = L.layerGroup().addTo(this.map);
    this.visibilityLayers.push(layerGroup);

    // Performance Tuning:
    // Batch size determines how many zones to draw before yielding.
    // Too small = overhead from yielding. Too large = UI jank.
    // 100-200 is usually a sweet spot for simple rectangles on desktop.
    const BATCH_SIZE = 150; 
    let processedIndex = 0;

    // Helper: Promisified RequestAnimationFrame for clean yielding
    const yieldToBrowser = () => new Promise(resolve => requestAnimationFrame(resolve));

    // Update legend immediately so user sees what keys mean
    this.updateLegend(colors);

    // Chunked Processing Loop
    while (processedIndex < visibilityData.length) {
      const batchEnd = Math.min(processedIndex + BATCH_SIZE, visibilityData.length);
      
      // Process current batch
      for (let i = processedIndex; i < batchEnd; i++) {
        const zone = visibilityData[i];
        
        // Safety check for invalid coords
        if (isNaN(zone.latitude) || isNaN(zone.longitude_start)) continue;

        const step = zone.step || 1.0;
        const bounds = [
          [zone.latitude, zone.longitude_start],
          [zone.latitude + step, zone.longitude_end]
        ];

        // Fallback ke level 5 (Impossible - Dark Red) jika level tidak valid
        const style = colors[zone.visibility_level] || colors[5];

        // DEBUG: Log first few rectangles to verify color mapping
        if (i < 3) {
          console.log(`🎨 Rect ${i}: visibility_level=${zone.visibility_level}, style=`, style);
        }

        // Ekstrak komponen RGB dan opacity dari string rgba
        // Format: rgba(r, g, b, opacity)
        const rgbaMatch = style.color.match(/rgba\((\d+),\s*(\d+),\s*(\d+),\s*([\d.]+)\)/);
        const fillColor = rgbaMatch
          ? `rgb(${rgbaMatch[1]}, ${rgbaMatch[2]}, ${rgbaMatch[3]})`
          : style.color;
        const fillOpacity = rgbaMatch ? parseFloat(rgbaMatch[4]) : 0.5;

        const rect = L.rectangle(bounds, {
          stroke: false,
          fillColor: fillColor,
          fillOpacity: fillOpacity,
          renderer: canvasRenderer,
          interactive: true
        });

        // Scientific Tooltip (Lightweight)
        // Note: binding thousands of tooltips can be heavy. considering lightweight alternative if still slow.
        // For now, standard binding is okay with virtual rendering.
        rect.bindTooltip(`
          <div class="text-[10px]">
            <span class="font-bold">${style.label}</span><br>
            q: <span class="font-mono text-primary">${zone.q_value.toFixed(2)}</span><br>
            Lat: <span class="font-mono">${zone.latitude.toFixed(1)}</span>
          </div>
        `, { sticky: true, opacity: 0.9, direction: 'top' });
        
        rect.addTo(layerGroup);
      }

      processedIndex = batchEnd;

      // Critical: Yield to main thread to allow browser to paint loading spinner frame
      await yieldToBrowser();
    }

    // Render contour lines between different visibility zones
    this.renderContourLines(visibilityData, layerGroup);

    console.log('✅ Async rendering complete');
  }

  // Render contour lines at boundaries between different visibility levels
  renderContourLines(visibilityData, layerGroup) {
    if (!visibilityData || visibilityData.length === 0) return;

    console.log('📏 Rendering contour lines...');

    // Create a map for quick lookup by grid position
    const gridMap = new Map();
    visibilityData.forEach(zone => {
      const key = `${zone.latitude.toFixed(1)},${zone.longitude_start.toFixed(1)}`;
      gridMap.set(key, zone);
    });

    const step = visibilityData[0]?.step || 2.0;
    const contourLines = [];

    // Contour line colors for each boundary
    const contourColors = {
      '1-2': '#006400',  // Dark green - boundary between A and B
      '2-3': '#B8860B',  // Dark goldenrod - boundary between B and C
      '3-4': '#8B0000',  // Dark red - boundary between C and D
    };

    // Find edges between different visibility levels
    visibilityData.forEach(zone => {
      const lat = zone.latitude;
      const lon = zone.longitude_start;
      const level = zone.visibility_level;

      // Check right neighbor
      const rightKey = `${lat.toFixed(1)},${(lon + step).toFixed(1)}`;
      const rightZone = gridMap.get(rightKey);
      if (rightZone && rightZone.visibility_level !== level) {
        const boundaryKey = this.getBoundaryKey(level, rightZone.visibility_level);
        if (boundaryKey) {
          contourLines.push({
            coords: [[lat, lon + step], [lat + step, lon + step]],
            color: contourColors[boundaryKey] || '#333'
          });
        }
      }

      // Check bottom neighbor
      const bottomKey = `${(lat + step).toFixed(1)},${lon.toFixed(1)}`;
      const bottomZone = gridMap.get(bottomKey);
      if (bottomZone && bottomZone.visibility_level !== level) {
        const boundaryKey = this.getBoundaryKey(level, bottomZone.visibility_level);
        if (boundaryKey) {
          contourLines.push({
            coords: [[lat + step, lon], [lat + step, lon + step]],
            color: contourColors[boundaryKey] || '#333'
          });
        }
      }
    });

    // Draw contour lines
    contourLines.forEach(line => {
      const polyline = L.polyline(line.coords, {
        color: line.color,
        weight: 2,
        opacity: 0.8,
        dashArray: null
      });
      polyline.addTo(layerGroup);
    });

    console.log(`📏 Rendered ${contourLines.length} contour line segments`);
  }

  // Helper to get boundary key for contour color
  getBoundaryKey(level1, level2) {
    const min = Math.min(level1, level2);
    const max = Math.max(level1, level2);
    if (max - min === 1) {
      return `${min}-${max}`;
    }
    return null; // Only draw contours between adjacent levels
  }

  updateLegend(colors) {
    const legendContainer = document.getElementById('map-legend-list');
    if (!legendContainer) return;

    // Urutan legend: A (level 1) -> B (level 2) -> C (level 3) -> D (level 4)
    // Sorted by level number ascending untuk urutan A-B-C-D yang intuitif
    legendContainer.innerHTML = Object.entries(colors)
      .sort((a, b) => parseInt(a[0]) - parseInt(b[0]))  // Sort by level ascending
      .map(([level, info]) => {
        const isTransparent = info.color.includes('rgba(0, 0, 0, 0.0)');
        const colorBox = isTransparent
          ? `<div class="w-4 h-4 rounded-xs shrink-0 ring-1 ring-base-content/20 bg-transparent border-dash-2"></div>`
          : `<div class="w-4 h-4 rounded-xs shrink-0 ring-1 ring-black/10" style="background-color: ${info.color.replace(/0\.\d+/, '0.8')};"></div>`;

        const labelParts = info.label.split(':');
        const code = labelParts[0].trim();
        const desc = labelParts[1] ? labelParts[1].trim() : '';

        return `
          <div class="flex items-center gap-2 p-2 bg-base-100/50 rounded-lg shadow-xs border border-base-content/5">
            ${colorBox}
            <div class="flex flex-col">
              <span class="text-[10px] font-bold leading-tight">${code}</span>
              <span class="text-[9px] opacity-60 leading-tight">${desc}</span>
            </div>
          </div>
        `;
      }).join('');
  }

  // Set the primary marker for the calculation site
  updateCurrentLocationMarker(location, ephemeris = null) {
    if (!this.map) return;
    
    // Clear previous focal marker
    if (this.currentLocationMarker) {
      this.map.removeLayer(this.currentLocationMarker);
    }

    const { latitude, longitude } = location;
    
    // Primary Calculation Point with Pulse
    this.currentLocationMarker = L.marker([latitude, longitude], {
      icon: L.divIcon({
        className: 'custom-location-icon',
        html: `<div class="w-5 h-5 bg-primary border-2 border-white rounded-full shadow-lg pulse-animation"></div>`,
        iconSize: [24, 24],
        iconAnchor: [12, 12]
      }),
      zIndexOffset: 1000
    }).addTo(this.map);

    this.currentLocationMarker.bindPopup(`
      <div class="p-3 min-w-[140px] glass-panel rounded-lg border-0 shadow-xl">
        <div class="text-[9px] uppercase font-mono opacity-60 mb-1 tracking-wider">${this.t('map.observationSite', 'Observation Site')}</div>
        <div class="text-xs font-bold border-b border-base-content/10 pb-2 mb-2">${this.t('map.globalReferencePoint', 'Global Reference Point')}</div>
        <div class="text-[10px] space-y-1.5 font-mono">
          <div class="flex justify-between items-center"><span class="opacity-70">${this.t('labels.latitudeShort', 'LAT')}:</span> <span class="font-bold text-primary">${latitude.toFixed(4)}°</span></div>
          <div class="flex justify-between items-center"><span class="opacity-70">${this.t('labels.longitudeShort', 'LON')}:</span> <span class="font-bold text-primary">${longitude.toFixed(4)}°</span></div>
        </div>
      </div>
    `, { className: 'modern-popup' });

    this.map.setView([latitude, longitude], this.map.getZoom() || 5);
  }


  // Render prayer time curves as polylines
  renderPrayerTimes(prayerData) {
    console.log('🕌 Rendering prayer times:', prayerData);
    this.clearPrayerTimeLayers();
    if (!prayerData || !Array.isArray(prayerData)) return;

    prayerData.forEach(curve => {
      if (!curve.coordinates || !Array.isArray(curve.coordinates)) return;
      const polyline = L.polyline(curve.coordinates, {
        color: this.getPrayerTimeColor(curve.prayerType),
        weight: 2,
        opacity: 0.8
      });
      polyline.addTo(this.map);
      this.prayerTimeLayers.push(polyline);

      // Create popup content safely using DOM (no template literals with unescaped data)
      const popupContent = document.createElement('div');
      popupContent.innerHTML = `<b>${this.escapeHtml(curve.prayerType)}</b><br>Time: ${this.escapeHtml(curve.time || 'N/A')}`;
      polyline.bindPopup(popupContent);
    });
  }

  // Helper to escape HTML content
  escapeHtml(text) {
    if (typeof text !== 'string') return text;
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
  }

  getPrayerTimeColor(prayerType) {
    const colors = { 'Fajr': '#4a90e2', 'Dhuhr': '#f5a623', 'Asr': '#e94b3c', 'Maghrib': '#9b59b6', 'Isha': '#2ecc71', 'default': '#95a5a6' };
    return colors[prayerType] || colors.default;
  }

  calculateTimezone(longitude) {
    return Math.round(longitude / 15);
  }

  clearMarkers() {
    this.markers.forEach(marker => this.map.removeLayer(marker));
    this.markers = [];
    console.log('🧹 Cleared all markers');
  }

  // Handle map click (duplicate - remove this method, use the one above)
  handleMapClick(event) {
    const { lat, lng } = event.latlng;
    const marker = L.marker([lat, lng]).addTo(this.map);

    // Create popup content safely using DOM (no inline onclick)
    const popupContent = document.createElement('div');
    popupContent.className = 'text-xs';
    popupContent.innerHTML = `
      <b>${this.t('map.locationSelected', 'Location Selected')}</b><br>
      Lat: <span class="font-mono">${lat.toFixed(6)}</span><br>
      Lon: <span class="font-mono">${lng.toFixed(6)}</span><br>
      <button class="btn btn-xs btn-primary mt-2 select-location-btn">${this.t('labels.useThisLocation', 'Use This Location')}</button>
    `;

    // Add event listener to button (safe approach)
    const selectBtn = popupContent.querySelector('.select-location-btn');
    if (selectBtn) {
      selectBtn.addEventListener('click', () => {
        this.dispatchEvent(new CustomEvent('location-selected', {
          detail: { location: { latitude: lat, longitude: lng, elevation: 0, timezone: this.calculateTimezone(lng) } },
          bubbles: true
        }));
        marker.closePopup();
      });
    }

    marker.bindPopup(popupContent).openPopup();
    this.markers.push(marker);
  }

  fitToData() {
    const allLayers = [...this.visibilityLayers, ...this.prayerTimeLayers, ...this.markers];
    if (allLayers.length > 0 && this.map) {
      const group = L.featureGroup(allLayers);
      this.map.fitBounds(group.getBounds().pad(0.1));
    }
  }

  clearVisibilityLayers() {
    this.visibilityLayers.forEach(layer => this.map.removeLayer(layer));
    this.visibilityLayers = [];
  }

  clearPrayerTimeLayers() {
    this.prayerTimeLayers.forEach(layer => this.map.removeLayer(layer));
    this.prayerTimeLayers = [];
  }

  /**
   * Save the current map view as a PNG image
   * Uses native canvas export for best quality
   */
  async saveMapAsImage() {
    if (!this.map) {
      console.error('❌ No map to export');
      return;
    }

    try {
      console.log('📸 Capturing map image...');

      // Use leaflet-image for better map rendering
      // (html2canvas can have issues with Leaflet tiles)
      // For simplicity, we'll use a canvas-based approach
      const mapContainer = this.querySelector('#map');
      
      // Wait for any pending tile loads
      await new Promise(resolve => setTimeout(resolve, 500));

      // Get map size
      const size = this.map.getSize();
      const canvas = document.createElement('canvas');
      canvas.width = size.x;
      canvas.height = size.y;
      const ctx = canvas.getContext('2d');

      // Get the map pane and create an image from it
      const mapPane = this.map.getPanes().mapPane;
      
      // Use html2canvas as fallback for capturing the entire map
      // This is loaded dynamically to avoid increasing bundle size
      const html2canvas = (await import('https://cdn.jsdelivr.net/npm/html2canvas@1.4.1/+esm')).default;
      
      const capturedCanvas = await html2canvas(mapContainer, {
        useCORS: true,
        allowTaint: true,
        backgroundColor: '#add8e6',
        logging: false,
        width: size.x,
        height: size.y
      });

      // Convert to blob
      const blob = await new Promise(resolve => {
        capturedCanvas.toBlob(resolve, 'image/png');
      });

      if (!blob) {
        throw new Error('Failed to create image blob');
      }

      // Generate filename
      const timestamp = new Date().toISOString().split('T')[0];
      const mapType = this.currentMapType === 'new' ? 'new' : 'old';
      const filename = `hilal_map_${mapType}_${timestamp}.png`;

      // Convert blob to array buffer
      const arrayBuffer = await blob.arrayBuffer();
      const uint8Array = new Uint8Array(arrayBuffer);

      // Use Tauri's save dialog
      const { save } = await import('@tauri-apps/plugin-dialog');
      const { writeFile } = await import('@tauri-apps/plugin-fs');

      const filePath = await save({
        defaultPath: filename,
        filters: [{
          name: 'PNG Image',
          extensions: ['png']
        }]
      });

      if (filePath) {
        await writeFile(filePath, uint8Array);
        console.log('✅ Map saved successfully to:', filePath);
        
        // Show success message (you can customize this)
        alert(this.t('map.saveSuccess', 'Map saved successfully!'));
      } else {
        console.log('❌ Save cancelled by user');
      }

    } catch (error) {
      console.error('❌ Error saving map:', error);
      alert(this.t('map.saveError', 'Error saving map: ') + error.message);
    }
  }

  invalidateSize() {
    if (this.map) this.map.invalidateSize();
  }

  setCenter(latitude, longitude, zoom = 8) {
    if (this.map) this.map.setView([latitude, longitude], zoom);
  }
}


// Register custom element
customElements.define('map-visualization', MapVisualization);