#!/usr/bin/env node
const fs = require('fs');
const path = require('path');
const dwgGen = require('./index.node');

console.log('DWG Generator Test\n');

// Read template file
const templatePath = 'template_dxf/APtemplate20250806.dxf.zip.b64';
console.log(`Reading template: ${templatePath}`);
const templateB64 = fs.readFileSync(templatePath, 'utf8').replace(/\s/g, '');
console.log(`Template loaded: ${templateB64.length} bytes\n`);

// Read preprocessed shapes
const shapesPath = 'preprocessed_shapes.json.zip.b64';
console.log(`Reading shapes: ${shapesPath}`);
const shapesB64 = fs.readFileSync(shapesPath, 'utf8').replace(/\s/g, '');
console.log(`Shapes loaded: ${shapesB64.length} bytes\n`);

// Generate DWG
console.log('Calling generateDwg()...');
const startTime = Date.now();

try {
  const resultB64 = dwgGen.generateDwg(templateB64, shapesB64);
  const elapsed = Date.now() - startTime;
  
  console.log(`\n✅ Generation complete in ${elapsed}ms`);
  console.log(`Result size: ${resultB64.length} bytes\n`);
  
  // Save to results directory
  const outputPath = 'results/generated.dxf.zip.b64';
  fs.writeFileSync(outputPath, resultB64);
  console.log(`Saved to: ${outputPath}`);
  
  // Also save just the base64 decoded zip for inspection
  const zipBuffer = Buffer.from(resultB64, 'base64');
  const zipPath = 'results/generated.dxf.zip';
  fs.writeFileSync(zipPath, zipBuffer);
  console.log(`Saved zip: ${zipPath} (${zipBuffer.length} bytes)`);
  
  // Also generate document SVG
  console.log('\nGenerating document SVG...');
  const docSvg = dwgGen.generateDocumentSvg(templateB64, shapesB64);
  const docSvgPath = 'results/generated_document.svg';
  fs.writeFileSync(docSvgPath, docSvg);
  console.log(`Document SVG saved: ${docSvgPath} (${docSvg.length} bytes)`);
  
  console.log('\n✅ Test PASSED');
  
} catch (error) {
  console.error('\n❌ Test FAILED:', error.message);
  if (error.stack) {
    console.error(error.stack);
  }
  process.exit(1);
}
