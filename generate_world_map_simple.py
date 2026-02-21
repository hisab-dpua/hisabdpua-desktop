#!/usr/bin/env python3
"""
Simple World Map Generator using PIL/Pillow only (no matplotlib/numpy issues)
Generates a clean world map with coastlines and grid at 1440x720 resolution
"""

from PIL import Image, ImageDraw, ImageFont
import json
import os

# Map dimensions
WIDTH = 1440
HEIGHT = 720

print(f"Generating world map: {WIDTH}x{HEIGHT} pixels")

# Create transparent image
img = Image.new('RGBA', (WIDTH, HEIGHT), (0, 0, 0, 0))
draw = ImageDraw.Draw(img)

def lon_to_x(lon):
    """Convert longitude (-180 to 180) to x pixel (0 to WIDTH)"""
    return int((lon + 180) * WIDTH / 360)

def lat_to_y(lat):
    """Convert latitude (-90 to 90) to y pixel (HEIGHT to 0, inverted)"""
    return int((90 - lat) * HEIGHT / 180)

print("Drawing coordinate grid...")

# Grid lines
grid_color = (48, 48, 48, 200)  # Dark gray
grid_minor_color = (64, 64, 64, 128)  # Lighter gray, more transparent

# Major gridlines (30°)
for lon in range(-180, 181, 30):
    x = lon_to_x(lon)
    draw.line([(x, 0), (x, HEIGHT)], fill=grid_color, width=1)

for lat in range(-90, 91, 30):
    y = lat_to_y(lat)
    draw.line([(0, y), (WIDTH, y)], fill=grid_color, width=1)

# Minor gridlines (10°)
for lon in range(-180, 181, 10):
    if lon % 30 != 0:
        x = lon_to_x(lon)
        # Dotted line effect
        for y in range(0, HEIGHT, 4):
            draw.point((x, y), fill=grid_minor_color)
            draw.point((x, y+1), fill=grid_minor_color)

for lat in range(-90, 91, 10):
    if lat % 30 != 0:
        y = lat_to_y(lat)
        # Dotted line effect
        for x in range(0, WIDTH, 4):
            draw.point((x, y), fill=grid_minor_color)
            draw.point((x, y+1), fill=grid_minor_color)

# Equator and Prime Meridian - more prominent
equator_color = (32, 32, 32, 230)
draw.line([(0, lat_to_y(0)), (WIDTH, lat_to_y(0))], fill=equator_color, width=2)
draw.line([(lon_to_x(0), 0), (lon_to_x(0), HEIGHT)], fill=equator_color, width=2)

# Draw coastlines from Natural Earth data
land_file = "ne_data/ne_50m_land.geojson"
if os.path.exists(land_file):
    print("Rendering coastlines from Natural Earth 50m data...")
    try:
        with open(land_file, 'r') as f:
            data = json.load(f)

        coastline_color = (70, 130, 180, 200)  # Steel blue - jelas untuk coastlines

        for feature in data['features']:
            geom_type = feature['geometry']['type']
            coords = feature['geometry']['coordinates']

            def draw_polygon_outline(polygon):
                """Draw polygon outline (coastlines)"""
                points = [(lon_to_x(lon), lat_to_y(lat)) for lon, lat in polygon]
                if len(points) > 1:
                    draw.line(points, fill=coastline_color, width=2)

            if geom_type == 'Polygon':
                for polygon in coords:
                    draw_polygon_outline(polygon)

            elif geom_type == 'MultiPolygon':
                for multi_polygon in coords:
                    for polygon in multi_polygon:
                        draw_polygon_outline(polygon)

        print("✓ Coastlines rendered successfully")
    except Exception as e:
        print(f"⚠ Error rendering coastlines: {e}")
else:
    print(f"⚠ Land data not found: {land_file}")

# Draw country borders
borders_file = "ne_data/ne_50m_admin_0_countries.geojson"
if os.path.exists(borders_file):
    print("Rendering country borders...")
    try:
        with open(borders_file, 'r') as f:
            data = json.load(f)

        border_color = (120, 120, 120, 120)  # Light gray - subtle untuk country borders

        for feature in data['features']:
            geom_type = feature['geometry']['type']
            coords = feature['geometry']['coordinates']

            def draw_border_outline(polygon):
                """Draw border outline (dotted for distinction)"""
                points = [(lon_to_x(lon), lat_to_y(lat)) for lon, lat in polygon]
                if len(points) > 2:
                    # Draw dotted line untuk membedakan dari coastlines
                    for i in range(0, len(points)-1, 3):  # Skip every 3 points for dotted effect
                        if i+1 < len(points):
                            draw.line([points[i], points[i+1]], fill=border_color, width=1)

            if geom_type == 'Polygon':
                for polygon in coords:
                    draw_border_outline(polygon)

            elif geom_type == 'MultiPolygon':
                for multi_polygon in coords:
                    for polygon in multi_polygon:
                        draw_border_outline(polygon)

        print("✓ Country borders rendered successfully")
    except Exception as e:
        print(f"⚠ Error rendering borders: {e}")
else:
    print(f"⚠ Borders data not found: {borders_file}")

print("Adding coordinate labels...")

# Try to use a system font, fallback to default
try:
    font = ImageFont.truetype("/System/Library/Fonts/Helvetica.ttc", 12)
    font_small = ImageFont.truetype("/System/Library/Fonts/Helvetica.ttc", 10)
except:
    font = ImageFont.load_default()
    font_small = ImageFont.load_default()

label_color = (32, 32, 32, 255)
label_bg = (255, 255, 255, 230)

# Longitude labels
for lon in range(-150, 181, 30):
    label = '0°' if lon == 0 else f'{lon}°E' if lon > 0 else f'{abs(lon)}°W'
    x = lon_to_x(lon)
    y = lat_to_y(78)

    # Draw background box
    bbox = draw.textbbox((x, y), label, font=font, anchor="mm")
    draw.rectangle([bbox[0]-3, bbox[1]-2, bbox[2]+3, bbox[3]+2],
                   fill=label_bg, outline=grid_color)
    # Draw text
    draw.text((x, y), label, fill=label_color, font=font, anchor="mm")

# Add 180° label
x = lon_to_x(180)
y = lat_to_y(78)
bbox = draw.textbbox((x, y), '180°', font=font, anchor="mm")
draw.rectangle([bbox[0]-3, bbox[1]-2, bbox[2]+3, bbox[3]+2],
               fill=label_bg, outline=grid_color)
draw.text((x, y), '180°', fill=label_color, font=font, anchor="mm")

# Latitude labels
for lat in range(-60, 61, 30):
    label = '0°' if lat == 0 else f'{lat}°N' if lat > 0 else f'{abs(lat)}°S'
    x = lon_to_x(-168)
    y = lat_to_y(lat)

    # Draw background box
    bbox = draw.textbbox((x, y), label, font=font, anchor="lm")
    draw.rectangle([bbox[0]-2, bbox[1]-2, bbox[2]+2, bbox[3]+2],
                   fill=label_bg, outline=grid_color)
    # Draw text
    draw.text((x, y), label, fill=label_color, font=font, anchor="lm")

# Save
output_path = 'src/assets/world-map.png'
print(f"Saving to: {output_path}")
img.save(output_path, 'PNG')

print(f"\n{'='*60}")
print(f"✓ SUCCESS: World map baseline ready!")
print(f"{'='*60}")
print(f"File: {output_path}")
print(f"Size: {WIDTH}x{HEIGHT} pixels")
print(f"Features:")
print(f"  • Transparent background")
print(f"  • 50m resolution coastlines (BRIGHT BLUE)")
print(f"  • Country borders (gray)")
print(f"  • Coordinate grid (10° and 30° intervals)")
print(f"  • Labels with background boxes")
print(f"{'='*60}\n")
