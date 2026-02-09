#!/usr/bin/env python3
"""
Generate World Map Baseline for Hilal Visibility Map - Detailed Version
Uses Natural Earth 50m data for better detail and includes country borders
Creates a clean transparent world map with coordinate grid at 1440×720 resolution
"""

import matplotlib.pyplot as plt
import numpy as np
from PIL import Image
import urllib.request
import json
import os

# Map dimensions matching Odeh reference
WIDTH = 1440
HEIGHT = 720
DPI = 100

print(f"Generating detailed world map baseline: {WIDTH}×{HEIGHT} pixels")

# Download Natural Earth data if not exists
data_dir = "ne_data"
if not os.path.exists(data_dir):
    os.makedirs(data_dir)

# Download land data (50m resolution for more detail)
land_file = f"{data_dir}/ne_50m_land.geojson"
if not os.path.exists(land_file):
    print("Downloading Natural Earth land data (50m resolution)...")
    url = "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_50m_land.geojson"
    try:
        urllib.request.urlretrieve(url, land_file)
        print("✓ Downloaded land data")
    except Exception as e:
        print(f"⚠ Failed to download land: {e}")
        land_file = None
else:
    print("✓ Using existing land data")

# Download country borders data
borders_file = f"{data_dir}/ne_50m_admin_0_countries.geojson"
if not os.path.exists(borders_file):
    print("Downloading Natural Earth country borders (50m resolution)...")
    url = "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_50m_admin_0_countries.geojson"
    try:
        urllib.request.urlretrieve(url, borders_file)
        print("✓ Downloaded country borders")
    except Exception as e:
        print(f"⚠ Failed to download borders: {e}")
        borders_file = None
else:
    print("✓ Using existing country borders")

# Calculate figure size
fig_width = WIDTH / DPI
fig_height = HEIGHT / DPI

# Create figure with transparent background
fig, ax = plt.subplots(figsize=(fig_width, fig_height), dpi=DPI, facecolor='none')
ax.set_facecolor('none')
ax.set_xlim(-180, 180)
ax.set_ylim(-90, 90)
ax.set_aspect('equal')

# Remove axes
ax.set_xticks([])
ax.set_yticks([])
for spine in ax.spines.values():
    spine.set_visible(False)

print("Drawing coordinate grid...")

# Major gridlines (30°) - darker for visibility
for lon in range(-180, 181, 30):
    ax.axvline(x=lon, color='#303030', linewidth=0.6, alpha=0.8, zorder=1)
for lat in range(-90, 91, 30):
    ax.axhline(y=lat, color='#303030', linewidth=0.6, alpha=0.8, zorder=1)

# Minor gridlines (10°) - subtle
for lon in range(-180, 181, 10):
    if lon % 30 != 0:
        ax.axvline(x=lon, color='#404040', linewidth=0.3, alpha=0.5, linestyle=':', zorder=1)
for lat in range(-90, 91, 10):
    if lat % 30 != 0:
        ax.axhline(y=lat, color='#404040', linewidth=0.3, alpha=0.5, linestyle=':', zorder=1)

# Equator and Prime Meridian - more prominent
ax.axhline(y=0, color='#202020', linewidth=1.0, alpha=0.9, zorder=2)
ax.axvline(x=0, color='#202020', linewidth=1.0, alpha=0.9, zorder=2)

# Helper function to draw polygons
def draw_polygons(coords, geom_type, facecolor, edgecolor, linewidth, alpha, zorder):
    """Draw polygons from GeoJSON coordinates"""
    if geom_type == 'Polygon':
        for polygon in coords:
            polygon_array = np.array(polygon)
            ax.fill(polygon_array[:, 0], polygon_array[:, 1], 
                   facecolor=facecolor, edgecolor=edgecolor, 
                   linewidth=linewidth, alpha=alpha, zorder=zorder)
    
    elif geom_type == 'MultiPolygon':
        for multi_polygon in coords:
            for polygon in multi_polygon:
                polygon_array = np.array(polygon)
                ax.fill(polygon_array[:, 0], polygon_array[:, 1], 
                       facecolor=facecolor, edgecolor=edgecolor, 
                       linewidth=linewidth, alpha=alpha, zorder=zorder)

# Draw land from Natural Earth data
if land_file and os.path.exists(land_file):
    print("Rendering coastlines from Natural Earth 50m data...")
    try:
        with open(land_file, 'r') as f:
            data = json.load(f)
        
        for feature in data['features']:
            geom_type = feature['geometry']['type']
            coords = feature['geometry']['coordinates']
            
            # Draw only coastlines (no fill)
            if geom_type == 'Polygon':
                for polygon in coords:
                    polygon_array = np.array(polygon)
                    ax.plot(polygon_array[:, 0], polygon_array[:, 1], 
                           color='#00BFFF', linewidth=0.7, alpha=0.9, zorder=3)  # Bright blue
            
            elif geom_type == 'MultiPolygon':
                for multi_polygon in coords:
                    for polygon in multi_polygon:
                        polygon_array = np.array(polygon)
                        ax.plot(polygon_array[:, 0], polygon_array[:, 1], 
                               color='#00BFFF', linewidth=0.7, alpha=0.9, zorder=3)  # Bright blue
        
        print("✓ Coastlines rendered successfully")
    except Exception as e:
        print(f"⚠ Error rendering coastlines: {e}")

# Draw country borders
if borders_file and os.path.exists(borders_file):
    print("Rendering country borders...")
    try:
        with open(borders_file, 'r') as f:
            data = json.load(f)
        
        for feature in data['features']:
            geom_type = feature['geometry']['type']
            coords = feature['geometry']['coordinates']
            
            # Draw only borders (no fill)
            if geom_type == 'Polygon':
                for polygon in coords:
                    polygon_array = np.array(polygon)
                    ax.plot(polygon_array[:, 0], polygon_array[:, 1], 
                           color='#404040', linewidth=0.4, alpha=0.6, zorder=4)
            
            elif geom_type == 'MultiPolygon':
                for multi_polygon in coords:
                    for polygon in multi_polygon:
                        polygon_array = np.array(polygon)
                        ax.plot(polygon_array[:, 0], polygon_array[:, 1], 
                               color='#404040', linewidth=0.4, alpha=0.6, zorder=4)
        
        print("✓ Country borders rendered successfully")
    except Exception as e:
        print(f"⚠ Error rendering borders: {e}")

print("Adding coordinate labels...")

# Longitude labels - positioned INSIDE map boundaries
for lon in range(-150, 181, 30):  # Skip -180 to avoid edge overflow
    label = '0°' if lon == 0 else f'{lon}°E' if lon > 0 else f'{abs(lon)}°W'
    ax.text(lon, 78, label, ha='center', va='center', fontsize=7, color='#202020',
            bbox=dict(boxstyle='round,pad=0.3', facecolor='white', edgecolor='#303030', 
                     linewidth=0.5, alpha=0.9),
            zorder=10)

# Add 180° label (combined E/W)
ax.text(180, 78, '180°', ha='center', va='center', fontsize=7, color='#202020',
        bbox=dict(boxstyle='round,pad=0.3', facecolor='white', edgecolor='#303030', 
                 linewidth=0.5, alpha=0.9),
        zorder=10)

# Latitude labels - positioned INSIDE map boundaries  
for lat in range(-60, 61, 30):
    label = '0°' if lat == 0 else f'{lat}°N' if lat > 0 else f'{abs(lat)}°S'
    ax.text(-168, lat, label, ha='left', va='center', fontsize=7, color='#202020',
            bbox=dict(boxstyle='round,pad=0.3', facecolor='white', edgecolor='#303030',
                     linewidth=0.5, alpha=0.9),
            zorder=10)

# Save with tight layout to prevent label overflow
plt.tight_layout(pad=0)
plt.subplots_adjust(left=0, right=1, top=1, bottom=0, wspace=0, hspace=0)
output_path = 'src/assets/world-map.png'
print(f"Saving to: {output_path}")

# Force exact dimensions by using figure size without bbox_inches='tight'
fig.set_size_inches(fig_width, fig_height)
plt.savefig(output_path, dpi=DPI, pad_inches=0,
            facecolor='none', edgecolor='none', transparent=True)
plt.close()

# Verify and force resize if needed
img = Image.open(output_path)
actual_width, actual_height = img.size

print(f"\n{'='*60}")
print(f"VERIFICATION REPORT")
print(f"{'='*60}")
print(f"Expected: {WIDTH}×{HEIGHT} pixels")
print(f"Actual:   {actual_width}×{actual_height} pixels")

if actual_width != WIDTH or actual_height != HEIGHT:
    print(f"⚠ Forcing exact dimensions...")
    # Crop or resize to exact dimensions
    img_exact = Image.new('RGBA', (WIDTH, HEIGHT), (0, 0, 0, 0))
    
    # Center the image if it's slightly different
    offset_x = (WIDTH - actual_width) // 2
    offset_y = (HEIGHT - actual_height) // 2
    
    if offset_x >= 0 and offset_y >= 0:
        img_exact.paste(img, (offset_x, offset_y))
    else:
        # Crop if larger
        left = max(0, -offset_x)
        top = max(0, -offset_y)
        img = img.crop((left, top, left + WIDTH, top + HEIGHT))
        img_exact = img
    
    img_exact.save(output_path)
    print(f"✓ Forced to exact dimensions: {WIDTH}×{HEIGHT}")
else:
    print(f"✓ Perfect match!")

print(f"\n✓ SUCCESS: World map baseline ready!")
print(f"{'='*60}\n")
print(f"File: {output_path}")
print(f"Features:")
print(f"  • Transparent background")
print(f"  • 50m resolution coastlines (BRIGHT BLUE)")
print(f"  • Country borders included")
print(f"  • Coordinate grid (10° and 30° intervals)")
print(f"  • Labels positioned inside boundaries")
print(f"  • Exact dimensions: {WIDTH}×{HEIGHT} pixels")
print(f"  • Pixels per degree: 4 px/°")
