# Phase 3: Command & Frontend Integration - v2.1.4

## Overview

This branch implements the user-facing components that expose the choice between Classic (Meeus) and Modern (Astronomy-Engine) calculation engines. This phase focuses on updating commands, creating UI components, and managing engine selection state.

## Objectives

1. Update all astronomical commands to accept `engine_type` parameter
2. Implement provider factory pattern for engine instantiation
3. Add engine selection UI components
4. Persist engine preference in application settings
5. Add tooltips and educational content
6. Implement smooth UI transitions when switching engines
7. Add multi-language support for engine descriptions

## Key Deliverables

### 1. Backend Command Updates
- **File**: `src-tauri/src/commands/mod.rs`
- Update all astronomical commands with `EngineType` parameter
- Implement provider factory function
- Add engine validation and error handling

### 2. Provider Factory
- **File**: `src-tauri/src/astronomy/mod.rs`
- Create `create_provider()` function
- Handle engine type validation
- Return appropriate provider instance

### 3. Frontend UI Components
- **Files**: `src/components/EngineSelector.tsx`, `src/components/EngineInfoTooltip.tsx`
- Engine selection dropdown/toggle
- Real-time engine info tooltip
- Visual indicators for active engine

### 4. State Management
- **File**: `src/store/engineStore.ts` (or equivalent)
- Add `engineType` to global state
- Implement persistence
- Add migration logic for existing settings

### 5. Settings Integration
- **File**: `src/pages/Settings.tsx`
- Add engine mode option to settings page
- Provide clear descriptions for each engine
- Add reset to default option

## Technical Details

### EngineType Enum

```rust
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum EngineType {
    Classic,  // Jean Meeus algorithms (default)
    Modern,   // Astronomy-Engine library
}

impl Default for EngineType {
    fn default() -> Self {
        EngineType::Classic  // Maintain backward compatibility
    }
}

impl std::fmt::Display for EngineType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            EngineType::Classic => write!(f, "Classic (Jean Meeus)"),
            EngineType::Modern => write!(f, "Modern (Astronomy-Engine)"),
        }
    }
}
```

### Provider Factory

```rust
use crate::astronomy::{AstroProvider, MeeusProvider, EngineProvider};
use crate::commands::EngineType;

pub fn create_provider(engine_type: EngineType) -> Result<Box<dyn AstroProvider>, AstroError> {
    match engine_type {
        EngineType::Classic => {
            Ok(Box::new(MeeusProvider::new()))
        }
        EngineType::Modern => {
            Ok(Box::new(EngineProvider::new()?))
        }
    }
}
```

### Command Update Example

```rust
#[tauri::command]
pub async fn calculate_hilal(
    location: GeoLocation,
    date: GregorianDate,
    engine_type: EngineType,  // New parameter
) -> Result<HilalData, String> {
    // Create appropriate provider
    let provider = create_provider(engine_type)
        .map_err(|e| format!("Failed to create provider: {}", e))?;
    
    // Calculate hilal using provider
    let result = provider.calculate_hilal(&location, &date)
        .map_err(|e| format!("Calculation failed: {}", e))?;
    
    Ok(result)
}

#[tauri::command]
pub async fn calculate_prayer_times(
    location: GeoLocation,
    date: GregorianDate,
    engine_type: EngineType,
    calculation_method: String,
) -> Result<PrayerTimes, String> {
    let provider = create_provider(engine_type)
        .map_err(|e| format!("Failed to create provider: {}", e))?;
    
    let times = provider.calculate_prayer_times(&location, &date, &calculation_method)
        .map_err(|e| format!("Calculation failed: {}", e))?;
    
    Ok(times)
}

// Update all other astronomical commands similarly:
// - get_sun_moon_positions
// - get_rise_set_times
// - calculate_moon_phase
// - All map visualization commands
```

### Engine Selector Component

```typescript
import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/tauri';

interface EngineOption {
  value: 'meeus' | 'modern';
  label: string;
  description: string;
  accuracy: string;
  speed: string;
}

const engineOptions: EngineOption[] = [
  {
    value: 'meeus',
    label: 'Classic (Jean Meeus)',
    description: 'Traditional falak algorithms following international standards',
    accuracy: 'High (International Standard)',
    speed: 'Very Fast (Native Rust)',
  },
  {
    value: 'modern',
    label: 'Modern (Astronomy-Engine)',
    description: 'NASA/JPL-level precision for scientific analysis',
    accuracy: 'Very High (NASA/JPL Data)',
    speed: 'Fast (Hybrid C/Rust)',
  },
];

export function EngineSelector() {
  const [selectedEngine, setSelectedEngine] = useState<'meeus' | 'modern'>('meeus');
  const [isLoading, setIsLoading] = useState(false);

  useEffect(() => {
    // Load saved preference
    invoke('get_engine_preference').then((engine) => {
      if (engine) setSelectedEngine(engine);
    });
  }, []);

  const handleEngineChange = async (value: 'meeus' | 'modern') => {
    setIsLoading(true);
    try {
      await invoke('set_engine_preference', { engine: value });
      setSelectedEngine(value);
    } catch (error) {
      console.error('Failed to set engine preference:', error);
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <div className="engine-selector">
      <label className="engine-selector-label">
        Calculation Engine
      </label>
      <select
        value={selectedEngine}
        onChange={(e) => handleEngineChange(e.target.value as 'meeus' | 'modern')}
        disabled={isLoading}
        className="engine-select-dropdown"
      >
        {engineOptions.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
      <div className="engine-description">
        {engineOptions.find(opt => opt.value === selectedEngine)?.description}
      </div>
      <div className="engine-specs">
        <div className="engine-spec">
          <span className="spec-label">Accuracy:</span>
          <span className="spec-value">
            {engineOptions.find(opt => opt.value === selectedEngine)?.accuracy}
          </span>
        </div>
        <div className="engine-spec">
          <span className="spec-label">Speed:</span>
          <span className="spec-value">
            {engineOptions.find(opt => opt.value === selectedEngine)?.speed}
          </span>
        </div>
      </div>
    </div>
  );
}
```

### Engine Info Tooltip

```typescript
import React from 'react';

interface EngineInfoTooltipProps {
  engine: 'meeus' | 'modern';
  accuracy?: number;
  calculationTime?: number;
}

export function EngineInfoTooltip({ engine, accuracy, calculationTime }: EngineInfoTooltipProps) {
  const engineInfo = {
    meeus: {
      name: 'Jean Meeus (Classic)',
      method: 'Spherical Trigonometry',
      reference: 'Astronomical Algorithms 2nd Edition',
      useCase: 'Traditional falak calculations',
    },
    modern: {
      name: 'Astronomy-Engine (Modern)',
      method: '3D Dynamic Vectors',
      reference: 'JPL DE430/431 Ephemerides',
      useCase: 'Scientific research and analysis',
    },
  };

  const info = engineInfo[engine];

  return (
    <div className="engine-info-tooltip">
      <div className="engine-name">{info.name}</div>
      <div className="engine-method">
        <span className="method-label">Method:</span>
        <span className="method-value">{info.method}</span>
      </div>
      <div className="engine-reference">
        <span className="reference-label">Reference:</span>
        <span className="reference-value">{info.reference}</span>
      </div>
      <div className="engine-use-case">
        <span className="use-case-label">Best for:</span>
        <span className="use-case-value">{info.useCase}</span>
      </div>
      {accuracy !== undefined && (
        <div className="engine-accuracy">
          <span className="accuracy-label">Accuracy:</span>
          <span className="accuracy-value">{accuracy.toFixed(6)}°</span>
        </div>
      )}
      {calculationTime !== undefined && (
        <div className="engine-time">
          <span className="time-label">Calculation Time:</span>
          <span className="time-value">{calculationTime.toFixed(2)}ms</span>
        </div>
      )}
    </div>
  );
}
```

### State Management (Zustand Example)

```typescript
import { create } from 'zustand';
import { persist } from 'zustand/middleware';

interface EngineState {
  engineType: 'meeus' | 'modern';
  setEngineType: (engine: 'meeus' | 'modern') => void;
}

export const useEngineStore = create<EngineState>()(
  persist(
    (set) => ({
      engineType: 'meeus',  // Default to Classic
      setEngineType: (engine) => set({ engineType: engine }),
    }),
    {
      name: 'engine-storage',
      version: 1,
    }
  )
);
```

### Tauri Commands for Settings

```rust
#[tauri::command]
pub async fn get_engine_preference() -> Option<String> {
    SETTINGS.with(|settings| {
        settings.get("engine_preference").cloned()
    })
}

#[tauri::command]
pub async fn set_engine_preference(engine: String) -> Result<(), String> {
    if engine != "meeus" && engine != "modern" {
        return Err("Invalid engine type".to_string());
    }
    
    SETTINGS.with(|settings| {
        settings.set("engine_preference", engine);
    });
    
    Ok(())
}

#[tauri::command]
pub async fn reset_engine_preference() -> Result<(), String> {
    SETTINGS.with(|settings| {
        settings.delete("engine_preference");
    });
    
    Ok(())
}
```

## Commands to Update

### Core Calculation Commands
- `calculate_hilal`
- `calculate_prayer_times`
- `get_sun_moon_positions`
- `get_rise_set_times`
- `calculate_moon_phase`
- `get_elongation`

### Visualization Commands
- `get_map_data`
- `get_crescent_visibility`
- `get_prayer_times_calendar`
- `get_hilal_calendar`

### Utility Commands
- `get_engine_preference`
- `set_engine_preference`
- `reset_engine_preference`

## UI Components Structure

```
src/
├── components/
│   ├── EngineSelector.tsx          # Main engine selection dropdown
│   ├── EngineInfoTooltip.tsx       # Tooltip with engine details
│   ├── EngineComparison.tsx        # Side-by-side comparison (optional)
│   └── EngineIndicator.tsx        # Visual indicator of active engine
├── pages/
│   ├── Settings.tsx                # Settings page with engine option
│   └── Calculate.tsx               # Calculate page with engine toggle
├── store/
│   └── engineStore.ts              # Engine state management
└── hooks/
    └── useEngine.ts                # Custom hook for engine selection
```

## Multi-Language Support

### Translation Keys

```json
{
  "engine.classic.name": "Classic (Jean Meeus)",
  "engine.classic.description": "Traditional falak algorithms following international standards",
  "engine.classic.accuracy": "High (International Standard)",
  "engine.classic.speed": "Very Fast (Native Rust)",
  "engine.modern.name": "Modern (Astronomy-Engine)",
  "engine.modern.description": "NASA/JPL-level precision for scientific analysis",
  "engine.modern.accuracy": "Very High (NASA/JPL Data)",
  "engine.modern.speed": "Fast (Hybrid C/Rust)",
  "engine.label": "Calculation Engine",
  "engine.reset": "Reset to Default",
  "engine.tooltip.title": "Engine Information"
}
```

### Indonesian (ID)

```json
{
  "engine.classic.name": "Klasik (Jean Meeus)",
  "engine.classic.description": "Algoritma falak tradisional mengikuti standar internasional",
  "engine.classic.accuracy": "Tinggi (Standar Internasional)",
  "engine.classic.speed": "Sangat Cepat (Native Rust)",
  "engine.modern.name": "Modern (Astronomy-Engine)",
  "engine.modern.description": "Presisi tingkat NASA/JPL untuk analisis sains",
  "engine.modern.accuracy": "Sangat Tinggi (Data NASA/JPL)",
  "engine.modern.speed": "Cepat (Hybrid C/Rust)",
  "engine.label": "Mesin Kalkulasi",
  "engine.reset": "Reset ke Default",
  "engine.tooltip.title": "Informasi Mesin"
}
```

### Arabic (AR)

```json
{
  "engine.classic.name": "كلاسيكي (جان ميو)",
  "engine.classic.description": "خوارزميات الفلك التقليدية تتبع المعايير الدولية",
  "engine.classic.accuracy": "عالي (المعيار الدولي)",
  "engine.classic.speed": "سريع جداً (Rust الأصلي)",
  "engine.modern.name": "حديث (محرك الفلك)",
  "engine.modern.description": "دقة مستوى NASA/JPL للتحليل العلمي",
  "engine.modern.accuracy": "عالي جداً (بيانات NASA/JPL)",
  "engine.modern.speed": "سريع (C/Rust الهجين)",
  "engine.label": "محرك الحساب",
  "engine.reset": "إعادة التعيين إلى الافتراضي",
  "engine.tooltip.title": "معلومات المحرك"
}
```

## Integration Points

### With Phase 1
- Uses `AstroProvider` trait
- Uses same data structures
- Depends on trait system being complete

### With Phase 2
- Integrates `EngineProvider` for Modern option
- Uses provider factory to instantiate engines
- Validates engine types

### With Phase 4
- Engine selection affects Schaefer model calculations
- ΔT model works with both engines
- Advanced physics models respect engine choice

### With Phase 5
- Visualization shows which engine is active
- Engine comparison overlay displays both results
- 3D visualization uses selected engine's data

## Known Challenges

1. **State Synchronization**: Ensuring UI state matches backend
   - **Mitigation**: Use Tauri events for state changes, implement optimistic updates

2. **Performance**: Engine switching may cause recalculations
   - **Mitigation**: Implement caching, lazy loading, show loading indicators

3. **User Confusion**: Users may not understand engine differences
   - **Mitigation**: Clear labels, tooltips, educational content, default to Classic

4. **Migration**: Existing users may have no engine preference
   - **Mitigation**: Default to Classic, show one-time explanation, provide reset option

## Success Criteria

- [ ] All commands updated with `engine_type` parameter
- [ ] Provider factory implemented and tested
- [ ] UI components created and integrated
- [ ] Engine preference persists across sessions
- [ ] Multi-language support complete
- [ ] Smooth transitions when switching engines
- [ ] No breaking changes to existing functionality
- [ ] All automated tests passing
- [ ] Code review completed

## Next Steps

After completing this phase:
1. Merge to `feature/hybrid-engine-v2.1.7`
2. Tag version `v2.1.4`
3. Create branch `phase4-physics-models`
4. Begin Phase 4 implementation

## References

- [Implementation Plan v2.1.7](../implementation_plan_v2.1.7.md)
- [Tauri Commands Documentation](https://tauri.app/v1/guides/features/command)
- [Zustand Documentation](https://docs.pmnd.rs/zustand/)
- [React State Management](https://react.dev/learn/managing-state)
- [i18n Documentation](https://www.i18next.com/)

## Notes

- This phase makes the engine choice visible to users
- Default engine remains Classic (Meeus) for backward compatibility
- Engine switching should be instant and seamless
- Consider adding "Compare Engines" feature for side-by-side results
- Add telemetry for tracking which engine users prefer
- Ensure accessibility compliance (keyboard navigation, screen readers)
