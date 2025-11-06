#!/usr/bin/env node
const fs = require('fs');
const dwgGen = require('./index.node');

console.log('SVG Generator Test\n');

// Read preprocessed shapes
const shapesPath = 'preprocessed_shapes.json.zip.b64';
console.log(`Reading shapes: ${shapesPath}`);
const shapesB64 = fs.readFileSync(shapesPath, 'utf8').replace(/\s/g, '');
console.log(`Shapes loaded: ${shapesB64.length} bytes\n`);

// Generate SVG
console.log('Calling generateSvg()...');
const startTime = Date.now();

try {
  const svgContent = dwgGen.generateSvg(shapesB64);
  const elapsed = Date.now() - startTime;
  
  console.log(`\n✅ Generation complete in ${elapsed}ms`);
  console.log(`SVG size: ${svgContent.length} bytes\n`);
  
  // Save to results directory
  const outputPath = 'results/generated.svg';
  fs.writeFileSync(outputPath, svgContent);
  console.log(`Saved to: ${outputPath}`);
  
  console.log('\n✅ Test PASSED');
  
} catch (error) {
  console.error('\n❌ Test FAILED:', error.message);
  if (error.stack) {
    console.error(error.stack);
  }
  process.exit(1);
}
