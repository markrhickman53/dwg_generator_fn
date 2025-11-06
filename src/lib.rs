mod shapes;
mod generator;
mod dxf_formatter;
mod svg_formatter;

use neon::prelude::*;
use generator::{generate_dwg, generate_svg, generate_document_svg};

/// Generate DWG from template and preprocessed shapes
/// 
/// Parameters:
/// - template_b64: base64-encoded zip-compressed DXF template
/// - shapes_b64: base64-encoded zip-compressed JSON of preprocessed shapes
/// 
/// Returns: base64-encoded zip-compressed DXF with PCB block added
fn generate_dwg_js(mut cx: FunctionContext) -> JsResult<JsString> {
    // Extract parameters
    let template_b64 = cx.argument::<JsString>(0)?.value(&mut cx);
    let shapes_b64 = cx.argument::<JsString>(1)?.value(&mut cx);
    
    // Call the generator
    let result = generate_dwg(&template_b64, &shapes_b64)
        .or_else(|e| cx.throw_error(format!("DWG generation error: {}", e)))?;
    
    Ok(cx.string(result))
}

/// Generate SVG from preprocessed shapes
/// 
/// Parameters:
/// - shapes_b64: base64-encoded zip-compressed JSON of preprocessed shapes
/// 
/// Returns: SVG string
fn generate_svg_js(mut cx: FunctionContext) -> JsResult<JsString> {
    // Extract parameter
    let shapes_b64 = cx.argument::<JsString>(0)?.value(&mut cx);
    
    // Call the generator
    let result = generate_svg(&shapes_b64)
        .or_else(|e| cx.throw_error(format!("SVG generation error: {}", e)))?;
    
    Ok(cx.string(result))
}

/// Generate SVG from complete document (template + inserted PCB block)
/// 
/// Parameters:
/// - template_b64: base64-encoded zip-compressed DXF template
/// - shapes_b64: base64-encoded zip-compressed JSON of preprocessed shapes
/// 
/// Returns: SVG string of complete document
fn generate_document_svg_js(mut cx: FunctionContext) -> JsResult<JsString> {
    // Extract parameters
    let template_b64 = cx.argument::<JsString>(0)?.value(&mut cx);
    let shapes_b64 = cx.argument::<JsString>(1)?.value(&mut cx);
    
    // Call the generator
    let result = generate_document_svg(&template_b64, &shapes_b64)
        .or_else(|e| cx.throw_error(format!("Document SVG generation error: {}", e)))?;
    
    Ok(cx.string(result))
}

#[neon::main]
fn main(mut cx: ModuleContext) -> NeonResult<()> {
    cx.export_function("generateDwg", generate_dwg_js)?;
    cx.export_function("generateSvg", generate_svg_js)?;
    cx.export_function("generateDocumentSvg", generate_document_svg_js)?;
    Ok(())
}
