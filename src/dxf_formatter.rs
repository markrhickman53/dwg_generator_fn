use crate::shapes::{DxfData, Shape};
use dxf::{Drawing, Block, LwPolylineVertex};
use dxf::entities::*;
use std::io::Cursor;
use compress_encode::{decode_decompress, compress_encode, FileData};

/// Calculate the bounding box of all entities in model space
fn calculate_modelspace_bounds(drawing: &Drawing) -> (f64, f64, f64, f64) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    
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
            EntityType::Polyline(p) => {
                for v in p.vertices() {
                    min_x = min_x.min(v.location.x);
                    min_y = min_y.min(v.location.y);
                    max_x = max_x.max(v.location.x);
                    max_y = max_y.max(v.location.y);
                }
            }
            EntityType::Circle(c) => {
                min_x = min_x.min(c.center.x - c.radius);
                min_y = min_y.min(c.center.y - c.radius);
                max_x = max_x.max(c.center.x + c.radius);
                max_y = max_y.max(c.center.y + c.radius);
            }
            EntityType::Arc(arc) => {
                min_x = min_x.min(arc.center.x - arc.radius);
                min_y = min_y.min(arc.center.y - arc.radius);
                max_x = max_x.max(arc.center.x + arc.radius);
                max_y = max_y.max(arc.center.y + arc.radius);
            }
            EntityType::Text(text) => {
                min_x = min_x.min(text.location.x);
                min_y = min_y.min(text.location.y);
                max_x = max_x.max(text.location.x);
                max_y = max_y.max(text.location.y);
            }
            EntityType::MText(mtext) => {
                min_x = min_x.min(mtext.insertion_point.x);
                min_y = min_y.min(mtext.insertion_point.y);
                max_x = max_x.max(mtext.insertion_point.x);
                max_y = max_y.max(mtext.insertion_point.y);
            }
            _ => {}
        }
    }
    
    (min_x, min_y, max_x, max_y)
}

/// Calculate the bounding box of shapes
fn calculate_shape_bounds(dxf_data: &DxfData) -> (f64, f64, f64, f64) {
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

/// Load a DXF template from base64-encoded zip-compressed data
pub fn load_template(template_b64: &str) -> Result<Drawing, Box<dyn std::error::Error + Send + Sync>> {
    println!("Decoding template...");
    let template_files = decode_decompress(template_b64)?;
    if template_files.is_empty() {
        return Err("Template contains no files".into());
    }
    
    let template_content = &template_files[0].content;
    let mut cursor = Cursor::new(template_content);
    let mut drawing = Drawing::load(&mut cursor)?;
    println!("Template loaded: {} entities", drawing.entities().count());
    
    // Fix DIMADEC for QCAD compatibility (angular dimension precision)
    // QCAD requires DIMADEC (code 179) to be between 0 and 8
    // The dxf crate sets an invalid default value of 12
    for dim_style in drawing.dim_styles_mut() {
        dim_style.angular_dimension_precision = 0;
    }
    
    Ok(drawing)
}

/// Add a PCB block with shapes to the drawing and insert it into model space
pub fn add_pcb_block(drawing: &mut Drawing, dxf_data: &DxfData) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Calculate shape bounds
    let (shape_min_x, shape_min_y, shape_max_x, shape_max_y) = calculate_shape_bounds(dxf_data);
    let shape_width = shape_max_x - shape_min_x;
    let shape_height = shape_max_y - shape_min_y;
    let shape_center_x = (shape_min_x + shape_max_x) / 2.0;
    let shape_center_y = (shape_min_y + shape_max_y) / 2.0;
    
    println!("Shape bounds: ({:.2}, {:.2}) to ({:.2}, {:.2})", 
             shape_min_x, shape_min_y, shape_max_x, shape_max_y);
    println!("Shape size: {:.2} x {:.2}", shape_width, shape_height);
    
    // Create PCB block
    let mut pcb_block = Block::default();
    pcb_block.name = "PCB".to_string();
    
    // Convert shapes to DXF entities and add to PCB block
    for shape in &dxf_data.shapes {
        match shape {
            Shape::Polyline(pline) => {
                let mut entity = Entity::new(EntityType::LwPolyline(Default::default()));
                if let EntityType::LwPolyline(ref mut lw) = entity.specific {
                    lw.vertices = pline.vertices.iter().map(|v| LwPolylineVertex {
                        x: v.x,
                        y: v.y,
                        bulge: v.bulge,
                        starting_width: v.start_width,
                        ending_width: v.end_width,
                        id: 0,
                    }).collect();
                    lw.flags = if pline.is_closed { 1 } else { 0 };
                }
                pcb_block.entities.push(entity);
            }
            Shape::Circle(circle) => {
                let entity = Entity::new(EntityType::Circle(Circle {
                    center: dxf::Point::new(circle.center.x, circle.center.y, circle.center.z),
                    radius: circle.radius,
                    ..Default::default()
                }));
                pcb_block.entities.push(entity);
            }
        }
    }
    
    println!("Added {} entities to PCB block", pcb_block.entities.len());
    
    // Add PCB block to drawing
    drawing.add_block(pcb_block);
    
    // Calculate model space bounds from template entities
    let (ms_min_x, ms_min_y, ms_max_x, ms_max_y) = calculate_modelspace_bounds(drawing);
    let ms_width = ms_max_x - ms_min_x;
    let ms_height = ms_max_y - ms_min_y;
    let ms_center_x = (ms_min_x + ms_max_x) / 2.0;
    let ms_center_y = (ms_min_y + ms_max_y) / 2.0;
    
    println!("Model space bounds: ({:.2}, {:.2}) to ({:.2}, {:.2})",
             ms_min_x, ms_min_y, ms_max_x, ms_max_y);
    println!("Model space size: {:.2} x {:.2}", ms_width, ms_height);
    
    // Calculate scale to fill 1/2 vertical space
    let target_height = ms_height / 2.0;
    let scale = target_height / shape_height;
    
    println!("Scale factor: {:.4} (target height: {:.2})", scale, target_height);
    
    // Calculate insertion point to center the scaled block
    // The block is centered at shape_center, so we need to insert at:
    // ms_center - (shape_center * scale)
    let insert_x = ms_center_x - (shape_center_x * scale);
    let insert_y = ms_center_y - (shape_center_y * scale);
    
    println!("Inserting PCB block at ({:.2}, {:.2}) with scale {:.4}", insert_x, insert_y, scale);
    
    // Create INSERT entity
    let mut insert = Insert::default();
    insert.name = "PCB".to_string();
    insert.location = dxf::Point::new(insert_x, insert_y, 0.0);
    insert.x_scale_factor = scale;
    insert.y_scale_factor = scale;
    insert.z_scale_factor = scale;
    
    let insert_entity = Entity::new(EntityType::Insert(insert));
    drawing.add_entity(insert_entity);
    
    println!("Added INSERT entity for PCB block");
    
    Ok(())
}

/// Save drawing to base64-encoded zip-compressed format
pub fn save_drawing(drawing: &Drawing) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // Save drawing to memory
    let mut output_buffer = Vec::new();
    drawing.save(&mut output_buffer)?;
    println!("Generated DXF: {} bytes", output_buffer.len());
    
    // Compress and encode
    let files = vec![FileData {
        name: "generated.dxf".to_string(),
        content: output_buffer,
    }];
    
    let encoded = compress_encode(files, "generated")?;
    println!("Compressed and encoded: {} bytes", encoded.len());
    
    Ok(encoded)
}
