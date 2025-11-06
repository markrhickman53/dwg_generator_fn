use crate::shapes::DxfData;
use crate::{dxf_formatter, svg_formatter};
use compress_encode::decode_decompress;

pub fn generate_dwg(
    template_b64: &str,
    shapes_b64: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // 1. Load template DXF
    let mut drawing = dxf_formatter::load_template(template_b64)?;
    
    // 2. Decode and parse preprocessed shapes JSON
    println!("Decoding preprocessed shapes...");
    let shapes_files = decode_decompress(shapes_b64)?;
    if shapes_files.is_empty() {
        return Err("Shapes data contains no files".into());
    }
    
    let shapes_json = std::str::from_utf8(&shapes_files[0].content)?;
    let dxf_data: DxfData = serde_json::from_str(shapes_json)?;
    println!("Loaded {} shapes", dxf_data.shapes.len());
    
    // 3. Add PCB block with shapes to drawing
    dxf_formatter::add_pcb_block(&mut drawing, &dxf_data)?;
    
    // 4. Save drawing to base64-encoded zip format
    dxf_formatter::save_drawing(&drawing)
}

/// Generate SVG from template and preprocessed shapes (shapes only)
pub fn generate_svg(
    shapes_b64: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // 1. Decode and parse preprocessed shapes JSON
    println!("Decoding preprocessed shapes...");
    let shapes_files = decode_decompress(shapes_b64)?;
    if shapes_files.is_empty() {
        return Err("Shapes data contains no files".into());
    }
    
    let shapes_json = std::str::from_utf8(&shapes_files[0].content)?;
    let dxf_data: DxfData = serde_json::from_str(shapes_json)?;
    println!("Loaded {} shapes", dxf_data.shapes.len());
    
    // 2. Generate SVG
    svg_formatter::generate_svg(&dxf_data)
}

/// Generate SVG from complete DXF document (template + inserted PCB block)
pub fn generate_document_svg(
    template_b64: &str,
    shapes_b64: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // 1. Load template DXF
    let mut drawing = dxf_formatter::load_template(template_b64)?;
    
    // 2. Decode and parse preprocessed shapes JSON
    println!("Decoding preprocessed shapes...");
    let shapes_files = decode_decompress(shapes_b64)?;
    if shapes_files.is_empty() {
        return Err("Shapes data contains no files".into());
    }
    
    let shapes_json = std::str::from_utf8(&shapes_files[0].content)?;
    let dxf_data: DxfData = serde_json::from_str(shapes_json)?;
    println!("Loaded {} shapes", dxf_data.shapes.len());
    
    // 3. Add PCB block with shapes to drawing
    dxf_formatter::add_pcb_block(&mut drawing, &dxf_data)?;
    
    // 4. Generate SVG from complete drawing
    svg_formatter::generate_drawing_svg(&drawing)
}
