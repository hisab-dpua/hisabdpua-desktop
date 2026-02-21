// Enhanced 3D Crescent Visualizer Component
// Renders a more realistic 3D-like representation of the crescent moon

export class CrescentVisualizer3D extends HTMLElement {
  static get observedAttributes() {
    return ["illumination", "age", "width", "azimuth", "phase"];
  }

  constructor() {
    super();
    this.illumination = 0;
    this.age = 0;
    this.width = 200;
    this.azimuth = 0;
    this.phase = "waxing"; // 'waxing' or 'waning'
  }

  connectedCallback() {
    this.render();
  }

  attributeChangedCallback(name, oldValue, newValue) {
    if (oldValue === newValue) return;

    switch (name) {
      case "illumination":
        this.illumination = parseFloat(newValue);
        break;
      case "age":
        this.age = parseFloat(newValue);
        break;
      case "width":
        this.width = parseInt(newValue);
        break;
      case "azimuth":
        this.azimuth = parseFloat(newValue);
        break;
      case "phase":
        this.phase = newValue;
        break;
    }
    this.render();
  }

  render() {
    const r = 50;
    const cx = 50;
    const cy = 50;

    // Determine crescent characteristics based on illumination
    const illum = Math.max(0.001, Math.min(1, this.illumination));

    // Calculate phase angle for 3D effect
    // Phase angle is 0 at new moon, 180 at full moon
    const phaseAngle = illum * 180;

    // Determine if waxing or waning
    const isWaxing = this.phase === "waxing" || this.age < 14.7;

    // Create 3D-like gradient colors
    const litColor = "#fbbf24";
    const shadowColor = "#1a1a2e";
    const terminatorColor = "#ffd700";

    // Generate the crescent path based on illumination
    const path = this.generateCrescentPath(illum, isWaxing, r);

    // Calculate glow effect based on illumination
    const glowIntensity = Math.min(illum * 2, 1);
    const glowRadius = 20 + illum * 30;

    // Calculate visibility label
    const visibilityLabel = this.getVisibilityLabel(illum);
    const ageLabel = this.getAgeLabel(this.age);

    this.innerHTML = `
      <style>
        :host {
          display: block;
          font-family: system-ui, -apple-system, sans-serif;
        }
        .container {
          position: relative;
          padding: 16px;
          background: linear-gradient(135deg, rgba(15, 23, 42, 0.8), rgba(30, 41, 59, 0.9));
          border-radius: 16px;
          backdrop-filter: blur(10px);
          border: 1px solid rgba(255, 255, 255, 0.1);
        }
        .visualizer {
          position: relative;
          width: ${this.width}px;
          height: ${this.width}px;
          margin: 0 auto;
        }
        .crescent-container {
          position: relative;
          width: 100%;
          height: 100%;
          filter: drop-shadow(0 0 ${glowRadius}px rgba(251, 191, 36, ${glowIntensity * 0.5}));
        }
        .crescent-svg {
          width: 100%;
          height: 100%;
        }
        .moon-base {
          fill: url(#moonGradient3D);
        }
        .lit-surface {
          fill: url(#litGradient);
          filter: drop-shadow(0 0 10px rgba(251, 191, 36, 0.8));
        }
        .terminator {
          fill: none;
          stroke: ${terminatorColor};
          stroke-width: 0.5;
          opacity: 0.3;
        }
        .glow-overlay {
          position: absolute;
          top: 50%;
          left: 50%;
          transform: translate(-50%, -50%);
          width: 120%;
          height: 120%;
          background: radial-gradient(circle, ${litColor} 0%, transparent 70%);
          opacity: ${glowIntensity * 0.3};
          pointer-events: none;
        }
        .info-panel {
          margin-top: 16px;
          text-align: center;
        }
        .info-label {
          font-size: 10px;
          text-transform: uppercase;
          letter-spacing: 1px;
          color: rgba(255, 255, 255, 0.5);
          margin-bottom: 4px;
        }
        .info-value {
          font-size: 24px;
          font-weight: 700;
          color: #fbbf24;
          font-family: 'JetBrains Mono', monospace;
        }
        .info-sub {
          font-size: 12px;
          color: rgba(255, 255, 255, 0.6);
          font-family: 'JetBrains Mono', monospace;
          margin-top: 4px;
        }
        .phase-indicator {
          display: inline-flex;
          align-items: center;
          gap: 8px;
          padding: 4px 12px;
          background: rgba(251, 191, 36, 0.1);
          border-radius: 20px;
          font-size: 12px;
          color: #fbbf24;
          margin-top: 8px;
        }
        .phase-dot {
          width: 8px;
          height: 8px;
          border-radius: 50%;
          background: ${isWaxing ? "#4ade80" : "#f87171"};
          animation: pulse 2s infinite;
        }
        @keyframes pulse {
          0%, 100% { opacity: 1; }
          50% { opacity: 0.5; }
        }
      </style>
      
      <div class="container">
        <div class="visualizer">
          <div class="crescent-container">
            <svg class="crescent-svg" viewBox="0 0 100 100">
              <defs>
                <!-- 3D Moon gradient -->
                <radialGradient id="moonGradient3D" cx="30%" cy="30%" r="70%">
                  <stop offset="0%" stop-color="#2d2d44" />
                  <stop offset="50%" stop-color="#1a1a2e" />
                  <stop offset="100%" stop-color="#0a0a14" />
                </radialGradient>
                
                <!-- Lit surface gradient -->
                <radialGradient id="litGradient" cx="${isWaxing ? "70%" : "30%"}" cy="30%" r="70%">
                  <stop offset="0%" stop-color="#fff7ed" />
                  <stop offset="30%" stop-color="#fbbf24" />
                  <stop offset="100%" stop-color="#f59e0b" />
                </radialGradient>
                
                <!-- Glow filter -->
                <filter id="glow" x="-50%" y="-50%" width="200%" height="200%">
                  <feGaussianBlur stdDeviation="2" result="coloredBlur"/>
                  <feMerge>
                    <feMergeNode in="coloredBlur"/>
                    <feMergeNode in="SourceGraphic"/>
                  </feMerge>
                </filter>
              </defs>
              
              <!-- Base moon disc (shadow side) -->
              <circle cx="50" cy="50" r="48" class="moon-base" />
              
              <!-- Lit crescent surface -->
              <path d="${path}" class="lit-surface" filter="url(#glow)" />
              
              <!-- Optional: Add subtle terminator line -->
              ${illum > 0.05 ? `<path d="${this.generateTerminatorPath(illum, isWaxing, r)}" class="terminator" />` : ""}
            </svg>
            
            <!-- Outer glow -->
            <div class="glow-overlay"></div>
          </div>
        </div>
        
        <div class="info-panel">
          <div class="info-label">Illumination</div>
          <div class="info-value">${(illum * 100).toFixed(1)}%</div>
          <div class="info-sub">Age: ${ageLabel}</div>
          
          <div class="phase-indicator">
            <span class="phase-dot"></span>
            <span>${visibilityLabel}</span>
          </div>
        </div>
      </div>
    `;
  }

  generateCrescentPath(illumination, isWaxing, r) {
    if (illumination <= 0.001) return "";

    // For a realistic crescent, we need to calculate the terminator position
    // The terminator is an ellipse that moves across the moon face

    const outerRadius = 48;
    const cx = 50;
    const cy = 50;

    // Calculate the width of the illuminated portion
    // illumination 0 = new moon (thin crescent)
    // illumination 0.5 = first/third quarter (half moon)
    // illumination 1 = full moon

    if (illumination >= 0.99) {
      // Full moon - just return a circle
      return `M ${cx},${cy - outerRadius} 
              A ${outerRadius},${outerRadius} 0 1,1 ${cx},${cy + outerRadius}
              A ${outerRadius},${outerRadius} 0 1,1 ${cx},${cy - outerRadius}`;
    }

    // For crescent, we draw the outer arc and the inner terminator arc
    // The terminator position depends on illumination

    // Map illumination to terminator position (-1 to 1)
    // -1 = new moon (right side lit for waxing)
    // 0 = quarter (vertical terminator)
    // 1 = full moon

    const termPos = (illumination - 0.5) * 2; // -1 to 1

    // Calculate the inner ellipse parameters
    // The terminator is an ellipse with varying axis
    const innerRx = Math.abs(termPos) * outerRadius;

    // Determine sweep direction based on waxing/waning
    const sweepOuter = isWaxing ? 1 : 0;
    const sweepInner = isWaxing ? 0 : 1;

    if (illumination < 0.5) {
      // Crescent phase
      const startY = cy - outerRadius;
      const endY = cy + outerRadius;

      // Inner ellipse y-range
      const innerTop = cy - outerRadius * Math.sqrt(1 - termPos * termPos);
      const innerBottom = cy + outerRadius * Math.sqrt(1 - termPos * termPos);

      // Draw crescent
      return `M ${cx},${startY}
              A ${outerRadius},${outerRadius} 0 0,${sweepOuter} ${cx},${endY}
              A ${innerRx},${outerRadius} 0 0,${sweepInner} ${cx},${startY}`;
    } else {
      // Gibbous phase (more than half lit)
      const gibbousAmount = (illumination - 0.5) * 2;
      const innerRx = outerRadius * gibbousAmount;

      const startY = cy - outerRadius;
      const endY = cy + outerRadius;

      return `M ${cx},${startY}
              A ${outerRadius},${outerRadius} 0 0,${sweepOuter} ${cx},${endY}
              A ${innerRx},${outerRadius} 0 0,${sweepInner} ${cx},${startY}`;
    }
  }

  generateTerminatorPath(illumination, isWaxing, r) {
    // Generate a subtle terminator line for visual effect
    const outerRadius = 48;
    const cx = 50;
    const cy = 50;

    const termPos = (illumination - 0.5) * 2;
    const innerRx = Math.abs(termPos) * outerRadius;

    if (illumination >= 0.99) return "";

    return `M ${cx},${cy - outerRadius} 
            A ${innerRx},${outerRadius} 0 0,${isWaxing ? 1 : 0} ${cx},${cy + outerRadius}`;
  }

  getVisibilityLabel(illumination) {
    if (illumination < 0.01) return "New Moon - Tidak Terlihat";
    if (illumination < 0.05) return "Hilal Suang";
    if (illumination < 0.15) return "Hilal / Crescent";
    if (illumination < 0.35) return "First Quarter";
    if (illumination < 0.65) return "Gibbous";
    return "Full Moon - Bulan Purnama";
  }

  getAgeLabel(age) {
    const hours = age;
    if (hours < 1) return `${(hours * 60).toFixed(0)} menit`;
    if (hours < 24) return `${hours.toFixed(1)} jam`;
    const days = Math.floor(hours / 24);
    const remainingHours = hours % 24;
    return `${days} hari ${remainingHours.toFixed(0)} jam`;
  }
}

customElements.define("crescent-visualizer-3d", CrescentVisualizer3D);
