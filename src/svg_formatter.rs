use crate::shapes::{DxfData, Shape};
use dxf::{Drawing, entities::EntityType};
use std::f64::consts::PI;

/// Calculate the bounding box of all shapes
fn calculate_bounds(dxf_data: &DxfData) -> (f64, f64, f64, f64) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    
    for shape in &dxf_data.shapes {
        match shape {
            Shape::Polyline(pline) => {
                for v in &pline.vertices {
                    min_x = min_x.min(v.x);
                    min_y = min_y.min(v.y);
                    max_x = max_x.max(v.x);
                    max_y = max_y.max(v.y);
                }
            }
            Shape::Circle(circle) => {
                min_x = min_x.min(circle.center.x - circle.radius);
                min_y = min_y.min(circle.center.y - circle.radius);
                max_x = max_x.max(circle.center.x + circle.radius);
                max_y = max_y.max(circle.center.y + circle.radius);
            }
        }
    }
    
    (min_x, min_y, max_x, max_y)
}

/// Convert a polyline vertex with bulge to SVG arc or line
/// Returns the SVG path segment
fn vertex_to_svg_segment(
    x1: f64, y1: f64,
    x2: f64, y2: f64,
    bulge: f64,
) -> String {
    if bulge.abs() < 1e-10 {
        // Straight line
        format!("L {:.6} {:.6}", x2, y2)
    } else {
        // Arc segment
        // Bulge = tan(angle/4) where angle is the included angle of the arc
        let angle = 4.0 * bulge.atan();
        let chord_len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
        let radius = chord_len / (2.0 * (angle / 2.0).sin());
        
        let large_arc = if angle.abs() > PI { 1 } else { 0 };
        let sweep = if bulge > 0.0 { 1 } else { 0 };
        
        format!(
            "A {:.6} {:.6} 0 {} {} {:.6} {:.6}",
            radius.abs(), radius.abs(), large_arc, sweep, x2, y2
        )
    }
}

/// Generate SVG from preprocessed shapes
pub fn generate_svg(dxf_data: &DxfData) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    if dxf_data.shapes.is_empty() {
        return Err("No shapes to render".into());
    }
    
    // Calculate bounding box
    let (min_x, min_y, max_x, max_y) = calculate_bounds(dxf_data);
    let width = max_x - min_x;
    let height = max_y - min_y;
    
    // Add 5% margin
    let margin = 0.05;
    let margin_x = width * margin;
    let margin_y = height * margin;
    let view_min_x = min_x - margin_x;
    let view_min_y = min_y - margin_y;
    let view_width = width + 2.0 * margin_x;
    let view_height = height + 2.0 * margin_y;
    
    println!("SVG bounds: ({:.2}, {:.2}) to ({:.2}, {:.2})", min_x, min_y, max_x, max_y);
    println!("SVG viewport: {:.2} x {:.2}", view_width, view_height);
    
    let mut svg = String::new();
    svg.push_str(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" version="1.1"
     width="{:.2}mm" height="{:.2}mm"
     viewBox="{:.6} {:.6} {:.6} {:.6}">
  <!-- White background -->
  <rect x="{:.6}" y="{:.6}" width="{:.6}" height="{:.6}" fill="white"/>
  <g transform="scale(1,-1) translate(0,{:.6})" stroke="black" stroke-width="{:.4}" fill="none">
"#,
        view_width, view_height,
        view_min_x, view_min_y, view_width, view_height,
        view_min_x, view_min_y, view_width, view_height,
        -(view_min_y + view_height),
        width.max(height) * 0.002  // Stroke width as 0.2% of max dimension
    ));
    
    // Add shapes
    for shape in &dxf_data.shapes {
        match shape {
            Shape::Polyline(pline) => {
                if pline.vertices.is_empty() {
                    continue;
                }
                
                let first = &pline.vertices[0];
                let mut path = format!("M {:.6} {:.6}", first.x, first.y);
                
                for i in 0..pline.vertices.len() {
                    let next_i = (i + 1) % pline.vertices.len();
                    if !pline.is_closed && next_i == 0 {
                        break;
                    }
                    
                    let curr = &pline.vertices[i];
                    let next = &pline.vertices[next_i];
                    
                    path.push(' ');
                    path.push_str(&vertex_to_svg_segment(
                        curr.x, curr.y,
                        next.x, next.y,
                        curr.bulge
                    ));
                }
                
                if pline.is_closed {
                    path.push_str(" Z");
                }
                
                svg.push_str(&format!("    <path d=\"{}\" />\n", path));
            }
            Shape::Circle(circle) => {
                svg.push_str(&format!(
                    "    <circle cx=\"{:.6}\" cy=\"{:.6}\" r=\"{:.6}\" />\n",
                    circle.center.x, circle.center.y, circle.radius
                ));
            }
        }
    }
    
    svg.push_str("  </g>\n</svg>");
    
    println!("Generated SVG: {} bytes", svg.len());
    
    Ok(svg)
}

/// Generate SVG from complete DXF drawing (including template and inserted blocks)
pub fn generate_drawing_svg(drawing: &Drawing) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // Calculate bounding box from all entities
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    
    // Simple bounds from all entities (including INSERTs - we'll expand blocks later)
    for entity in drawing.entities() {
        match &entity.specific {
            EntityType::Line(line) => {
                min_x = min_x.min(line.p1.x).min(line.p2.x);
                min_y = min_y.min(line.p1.y).min(line.p2.y);
                max_x = max_x.max(line.p1.x).max(line.p2.x);
                max_y = max_y.max(line.p1.y).max(line.p2.y);
            }
            EntityType::LwPolyline(lw) => {
                for v in &lw.vertices {
                    min_x = min_x.min(v.x);
                    min_y = min_y.min(v.y);
                    max_x = max_x.max(v.x);
                    max_y = max_y.max(v.y);
                }
            }
            EntityType::Circle(c) => {
                min_x = min_x.min(c.center.x - c.radius);
                min_y = min_y.min(c.center.y - c.radius);
                max_x = max_x.max(c.center.x + c.radius);
                max_y = max_y.max(c.center.y + c.radius);
            }
            EntityType::Insert(insert) => {
                // For simplicity, just track insert point
                // A full implementation would expand the block
                min_x = min_x.min(insert.location.x);
                min_y = min_y.min(insert.location.y);
                max_x = max_x.max(insert.location.x);
                max_y = max_y.max(insert.location.y);
            }
            _ => {}
        }
    }
    
    let width = max_x - min_x;
    let height = max_y - min_y;
    
    // Add 2% margin
    let margin = 0.02;
    let margin_x = width * margin;
    let margin_y = height * margin;
    let view_min_x = min_x - margin_x;
    let view_min_y = min_y - margin_y;
    let view_width = width + 2.0 * margin_x;
    let view_height = height + 2.0 * margin_y;
    
    println!("Drawing SVG bounds: ({:.2}, {:.2}) to ({:.2}, {:.2})", min_x, min_y, max_x, max_y);
    println!("Drawing SVG viewport: {:.2} x {:.2}", view_width, view_height);
    
    let mut svg = String::new();
    svg.push_str(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" version="1.1"
     width="{:.2}mm" height="{:.2}mm"
     viewBox="{:.6} {:.6} {:.6} {:.6}">
  <!-- White background -->
  <rect x="{:.6}" y="{:.6}" width="{:.6}" height="{:.6}" fill="white"/>
  <g transform="scale(1,-1) translate(0,{:.6})" stroke="black" stroke-width="{:.4}" fill="none">
"#,
        view_width, view_height,
        view_min_x, view_min_y, view_width, view_height,
        view_min_x, view_min_y, view_width, view_height,
        -(view_min_y + view_height),
        width.max(height) * 0.001  // Thinner stroke for document view
    ));
    
    // Render all entities (template)
    svg.push_str("    <!-- Template entities -->\n");
    for entity in drawing.entities() {
        match &entity.specific {
            EntityType::Line(line) => {
                svg.push_str(&format!(
                    "    <line x1=\"{:.6}\" y1=\"{:.6}\" x2=\"{:.6}\" y2=\"{:.6}\" />\n",
                    line.p1.x, line.p1.y, line.p2.x, line.p2.y
                ));
            }
            EntityType::LwPolyline(lw) => {
                if lw.vertices.is_empty() {
                    continue;
                }
                
                let first = &lw.vertices[0];
                let mut path = format!("M {:.6} {:.6}", first.x, first.y);
                
                for i in 0..lw.vertices.len() {
                    let next_i = (i + 1) % lw.vertices.len();
                    let is_closed = (lw.flags & 1) != 0;
                    if !is_closed && next_i == 0 {
                        break;
                    }
                    
                    let curr = &lw.vertices[i];
                    let next = &lw.vertices[next_i];
                    
                    path.push(' ');
                    path.push_str(&vertex_to_svg_segment(
                        curr.x, curr.y,
                        next.x, next.y,
                        curr.bulge
                    ));
                }
                
                if (lw.flags & 1) != 0 {
                    path.push_str(" Z");
                }
                
                svg.push_str(&format!("    <path d=\"{}\" />\n", path));
            }
            EntityType::Circle(circle) => {
                svg.push_str(&format!(
                    "    <circle cx=\"{:.6}\" cy=\"{:.6}\" r=\"{:.6}\" />\n",
                    circle.center.x, circle.center.y, circle.radius
                ));
            }
            EntityType::Text(text) => {
                // Render text with proper alignment
                let font_size = text.text_height.max(1.0);
                
                // Map DXF horizontal justification to SVG text-anchor
                let text_anchor = match text.horizontal_text_justification {
                    dxf::enums::HorizontalTextJustification::Left => "start",
                    dxf::enums::HorizontalTextJustification::Center => "middle",
                    dxf::enums::HorizontalTextJustification::Right => "end",
                    dxf::enums::HorizontalTextJustification::Aligned => "start",
                    dxf::enums::HorizontalTextJustification::Middle => "middle",
                    dxf::enums::HorizontalTextJustification::Fit => "start",
                };
                
                // Map DXF vertical justification to SVG dominant-baseline
                let baseline = match text.vertical_text_justification {
                    dxf::enums::VerticalTextJustification::Baseline => "auto",
                    dxf::enums::VerticalTextJustification::Bottom => "auto",
                    dxf::enums::VerticalTextJustification::Middle => "middle",
                    dxf::enums::VerticalTextJustification::Top => "hanging",
                };
                
                svg.push_str(&format!(
                    "    <text x=\"{:.6}\" y=\"{:.6}\" font-size=\"{:.2}\" font-family=\"Arial,sans-serif\" fill=\"black\" stroke=\"none\" text-anchor=\"{}\" dominant-baseline=\"{}\" transform=\"scale(1,-1)\">{}</text>\n",
                    text.location.x, -text.location.y, font_size, text_anchor, baseline,
                    text.value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
                ));
            }
            EntityType::MText(mtext) => {
                // Render mtext - parse rich text formatting codes
                let font_size = mtext.initial_text_height.max(1.0);
                
                // Parse rich text formatting
                // Format: \fFontName|b0|i0|c0|p0;\HHeight;ActualText
                let text = &mtext.text;
                let mut is_bold = false;
                let mut is_italic = false;
                let mut height_multiplier = 1.0;
                
                // Extract font flags (b1=bold, i1=italic)
                if let Some(font_match) = regex::Regex::new(r"\\f[^;]*\|b(\d)").unwrap().captures(text) {
                    is_bold = font_match.get(1).map_or(false, |m| m.as_str() == "1");
                }
                if let Some(font_match) = regex::Regex::new(r"\\f[^;]*\|i(\d)").unwrap().captures(text) {
                    is_italic = font_match.get(1).map_or(false, |m| m.as_str() == "1");
                }
                
                // Extract height multiplier: \HNumber;
                if let Some(height_match) = regex::Regex::new(r"\\H([0-9.]+);").unwrap().captures(text) {
                    if let Ok(h) = height_match.get(1).unwrap().as_str().parse::<f64>() {
                        height_multiplier = h;
                    }
                }
                
                // Strip all formatting codes
                let mut clean_text = text.clone();
                
                // Remove font definitions: \fFontName|...;
                let re_font = regex::Regex::new(r"\\f[^;]*;").unwrap();
                clean_text = re_font.replace_all(&clean_text, "").to_string();
                
                // Remove height definitions: \HNumber;
                let re_height = regex::Regex::new(r"\\H[0-9.]+;").unwrap();
                clean_text = re_height.replace_all(&clean_text, "").to_string();
                
                // Remove color definitions: \cNumber;
                let re_color = regex::Regex::new(r"\\c[0-9]+;").unwrap();
                clean_text = re_color.replace_all(&clean_text, "").to_string();
                
                // Remove other common formatting codes
                clean_text = clean_text
                    .replace("\\P", " ")  // Paragraph breaks
                    .replace("\\p", " ")  // Paragraph breaks
                    .replace("\\L", "")   // Underline start
                    .replace("\\l", "")   // Underline end
                    .replace("\\O", "")   // Overline start
                    .replace("\\o", "")   // Overline end
                    .replace("\\K", "")   // Strike-through start
                    .replace("\\k", "");  // Strike-through end
                
                // Remove any remaining backslash codes
                let re_backslash = regex::Regex::new(r"\\[A-Za-z~]").unwrap();
                clean_text = re_backslash.replace_all(&clean_text, "").to_string();
                
                // Trim whitespace
                clean_text = clean_text.trim().to_string();
                
                if !clean_text.is_empty() {
                    let actual_font_size = font_size * height_multiplier;
                    let font_weight = if is_bold { "bold" } else { "normal" };
                    let font_style = if is_italic { "italic" } else { "normal" };
                    
                    // Map MTEXT attachment point to SVG alignment
                    // Attachment point values: 1=TopLeft, 2=TopCenter, 3=TopRight,
                    // 4=MiddleLeft, 5=MiddleCenter, 6=MiddleRight,
                    // 7=BottomLeft, 8=BottomCenter, 9=BottomRight
                    let (text_anchor, baseline) = match mtext.attachment_point {
                        dxf::enums::AttachmentPoint::TopLeft => ("start", "hanging"),
                        dxf::enums::AttachmentPoint::TopCenter => ("middle", "hanging"),
                        dxf::enums::AttachmentPoint::TopRight => ("end", "hanging"),
                        dxf::enums::AttachmentPoint::MiddleLeft => ("start", "middle"),
                        dxf::enums::AttachmentPoint::MiddleCenter => ("middle", "middle"),
                        dxf::enums::AttachmentPoint::MiddleRight => ("end", "middle"),
                        dxf::enums::AttachmentPoint::BottomLeft => ("start", "auto"),
                        dxf::enums::AttachmentPoint::BottomCenter => ("middle", "auto"),
                        dxf::enums::AttachmentPoint::BottomRight => ("end", "auto"),
                    };
                    
                    svg.push_str(&format!(
                        "    <text x=\"{:.6}\" y=\"{:.6}\" font-size=\"{:.2}\" font-family=\"Arial,sans-serif\" font-weight=\"{}\" font-style=\"{}\" fill=\"black\" stroke=\"none\" text-anchor=\"{}\" dominant-baseline=\"{}\" transform=\"scale(1,-1)\">{}</text>\n",
                        mtext.insertion_point.x, -mtext.insertion_point.y, actual_font_size,
                        font_weight, font_style, text_anchor, baseline,
                        clean_text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
                    ));
                }
            }
            EntityType::Insert(insert) => {
                // Render inserted block
                if let Some(block) = drawing.blocks().find(|b| b.name == insert.name) {
                    svg.push_str(&format!("    <!-- Inserted block: {} -->\n", insert.name));
                    svg.push_str(&format!(
                        "    <g transform=\"translate({:.6},{:.6}) scale({:.6},{:.6})\" stroke=\"red\" stroke-width=\"{:.4}\">\n",
                        insert.location.x, insert.location.y,
                        insert.x_scale_factor, insert.y_scale_factor,
                        1.0 / insert.x_scale_factor.max(0.001)  // Compensate for scale
                    ));
                    
                    // Render block entities
                    for block_entity in &block.entities {
                        match &block_entity.specific {
                            EntityType::LwPolyline(lw) => {
                                if lw.vertices.is_empty() {
                                    continue;
                                }
                                
                                let first = &lw.vertices[0];
                                let mut path = format!("M {:.6} {:.6}", first.x, first.y);
                                
                                for i in 0..lw.vertices.len() {
                                    let next_i = (i + 1) % lw.vertices.len();
                                    let is_closed = (lw.flags & 1) != 0;
                                    if !is_closed && next_i == 0 {
                                        break;
                                    }
                                    
                                    let curr = &lw.vertices[i];
                                    let next = &lw.vertices[next_i];
                                    
                                    path.push(' ');
                                    path.push_str(&vertex_to_svg_segment(
                                        curr.x, curr.y,
                                        next.x, next.y,
                                        curr.bulge
                                    ));
                                }
                                
                                if (lw.flags & 1) != 0 {
                                    path.push_str(" Z");
                                }
                                
                                svg.push_str(&format!("      <path d=\"{}\" />\n", path));
                            }
                            EntityType::Circle(circle) => {
                                svg.push_str(&format!(
                                    "      <circle cx=\"{:.6}\" cy=\"{:.6}\" r=\"{:.6}\" />\n",
                                    circle.center.x, circle.center.y, circle.radius
                                ));
                            }
                            _ => {}
                        }
                    }
                    
                    svg.push_str("    </g>\n");
                }
            }
            _ => {}
        }
    }
    
    svg.push_str("  </g>\n</svg>");
    
    println!("Generated drawing SVG: {} bytes", svg.len());
    
    Ok(svg)
}
