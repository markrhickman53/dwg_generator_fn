# DWG Generator Library

A Node.js native library for generating DXF/DWG files and SVG images from preprocessed PCB shapes.

## Features

- **DXF/DWG Generation**: Creates DXF files with PCB block from templates
- **SVG Generation**: Renders shapes as scalable vector graphics
- **Arc Support**: Handles polyline bulge values (arcs) in both formats
- **QCAD Compatible**: Fixed dimension style settings for proper QCAD import
- **No bzip2 dependency**: Suitable for deployment on Vercel and other serverless platforms

## API

### `generateDwg(templateB64, shapesB64)`

Generates a DXF file with shapes added to a PCB block.

**Parameters:**
- `templateB64`: Base64-encoded zip-compressed DXF template
- `shapesB64`: Base64-encoded zip-compressed JSON of preprocessed shapes

**Returns:** Base64-encoded zip-compressed DXF file

**Example:**
```javascript
const dwgGen = require('./index.node');
const dxfB64 = dwgGen.generateDwg(templateB64, shapesB64);
```

### `generateSvg(shapesB64)`

Generates an SVG image of the shapes.

**Parameters:**
- `shapesB64`: Base64-encoded zip-compressed JSON of preprocessed shapes

**Returns:** SVG string

**Example:**
```javascript
const dwgGen = require('./index.node');
const svg = dwgGen.generateSvg(shapesB64);
```

## Input Format

The `shapesB64` parameter should contain a JSON structure with this format:

```json
{
  "shapes": [
    {
      "Polyline": {
        "vertices": [
          {
            "x": 3.5459,
            "y": 28.7999,
            "bulge": 0.0,
            "start_width": 0.0,
            "end_width": 0.0
          }
        ],
        "is_closed": true
      }
    },
    {
      "Circle": {
        "center": { "x": 6.0, "y": 26.0, "z": 0.0 },
        "radius": 2.0
      }
    }
  ]
}
```

## Building

```bash
npm run build
```

## Testing

```bash
# Test DXF generation
npm test

# Test SVG generation
npm run test:svg

# Run all tests
npm run test:all
```

## Architecture

- `src/lib.rs` - Node.js bindings (Neon)
- `src/generator.rs` - Main generation logic
- `src/dxf_formatter.rs` - DXF file operations
- `src/svg_formatter.rs` - SVG generation
- `src/shapes.rs` - Shape data structures

## Dependencies

- **Rust**: dxf 0.5.0, neon 1.0, compress_encode (local)
- **Node.js**: None (native addon)
