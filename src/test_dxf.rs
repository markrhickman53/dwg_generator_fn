use crate::ServerResponse;
use dxf::Drawing;
use dxf::entities::EntityType;
use std::fs::File;
use std::io::{BufReader, BufWriter, Cursor};
use compress_encode::decode_decompress;

/// Test function that reads a DXF template, modifies text at a specific location,
/// and saves the result
/// 
/// This function:
/// 1. Reads template_dxf/APtemplate20250806.dxf
/// 2. Finds text in modelspace at x,y=527,37.5
/// 3. Appends "it's a bit rusty here!" to that text
/// 4. Saves the result as template_dxf/test_read.dxf
/// 5. Returns a completion response similar to the main dwg_generator
pub async fn process_test_dxf_job(server_response: ServerResponse) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
    let job_id = server_response.job.id;
    
    println!("[Job {}] Starting test DXF processing...", job_id);
    
    // Read the template DXF file
    let input_path = "template_dxf/APtemplate20250806.dxf";
    let output_path = "template_dxf/test_read.dxf";
    
    println!("[Job {}] Reading DXF from: {}", job_id, input_path);
    
    let file = File::open(input_path)?;
    let mut reader = BufReader::new(file);
    let mut drawing = Drawing::load(&mut reader)?;
    
    // Set the linear dimensions format to Decimal
    drawing.header.unit_format = dxf::enums::UnitFormat::Decimal;
    
    println!("[Job {}] DXF loaded successfully", job_id);
    println!("[Job {}] Drawing unit format: {:?}", job_id, drawing.header.unit_format);
    
    // Find and modify text at x,y=527,37.5
    let mut text_modified = false;
    let target_x = 527.0;
    let target_y = 37.5;
    let tolerance = 0.01; // Small tolerance for floating point comparison
    
    for entity in drawing.entities_mut() {
        match &mut entity.specific {
            EntityType::Text(ref mut text) => {
                // Check if this text is at the target location
                if (text.location.x - target_x).abs() < tolerance && 
                   (text.location.y - target_y).abs() < tolerance {
                    println!("[Job {}] Found text at ({}, {}): '{}'", 
                             job_id, text.location.x, text.location.y, text.value);
                    
                    // Append the phrase
                    text.value = format!("{} it's a bit rusty here!", text.value);
                    
                    println!("[Job {}] Modified text to: '{}'", job_id, text.value);
                    text_modified = true;
                    break;
                }
            },
            EntityType::MText(ref mut mtext) => {
                // Also check MText entities
                if (mtext.insertion_point.x - target_x).abs() < tolerance && 
                   (mtext.insertion_point.y - target_y).abs() < tolerance {
                    println!("[Job {}] Found MText at ({}, {}): '{}'", 
                             job_id, mtext.insertion_point.x, mtext.insertion_point.y, mtext.text);
                    
                    // Append the phrase
                    mtext.text = format!("{} it's a bit rusty here!", mtext.text);
                    
                    println!("[Job {}] Modified MText to: '{}'", job_id, mtext.text);
                    text_modified = true;
                    break;
                }
            },
            _ => {}
        }
    }
    
    if !text_modified {
        println!("[Job {}] Warning: No text found at location ({}, {})", 
                 job_id, target_x, target_y);
    }
    
    // Decode the shape object from the server response if present
    let mut shape_processed = false;
    if let Some(shape_value) = &server_response.shape {
        println!("[Job {}] Shape object found in server response", job_id);
        
        // Extract the base64 string from the shape value
        if let Some(shape_str) = shape_value.as_str() {
            println!("[Job {}] Decoding and decompressing shape data...", job_id);
            
            match decode_decompress(shape_str) {
                Ok(decoded_files) => {
                    println!("[Job {}] Decoded {} file(s) from shape data", job_id, decoded_files.len());
                    
                    // Process each decoded DXF file
                    for (idx, file_data) in decoded_files.iter().enumerate() {
                        println!("[Job {}] Processing file {}: {}", job_id, idx + 1, file_data.name);
                        
                        // Parse the DXF content
                        let mut cursor = Cursor::new(&file_data.content);
                        match Drawing::load(&mut cursor) {
                            Ok(shape_drawing) => {
                                println!("[Job {}] Loaded DXF with {} entities", 
                                         job_id, shape_drawing.entities().count());
                                
                                // Create or get the PCB block
                                let pcb_block_name = "PCB".to_string();
                                
                                // Add a new block to the drawing
                                let mut pcb_block = dxf::Block::default();
                                pcb_block.name = pcb_block_name.clone();
                                
                                // Copy entities from shape_drawing to the PCB block
                                for entity in shape_drawing.entities() {
                                    pcb_block.entities.push(entity.clone());
                                }
                                
                                drawing.add_block(pcb_block);
                                
                                println!("[Job {}] Added {} entities to PCB block", 
                                         job_id, shape_drawing.entities().count());
                                shape_processed = true;
                            }
                            Err(e) => {
                                eprintln!("[Job {}] Failed to parse DXF from shape data: {}", job_id, e);
                            }
                        }
                    }
                }
                Err(e) => {
                    eprintln!("[Job {}] Failed to decode shape data: {}", job_id, e);
                }
            }
        } else {
            println!("[Job {}] Shape value is not a string, skipping", job_id);
        }
    } else {
        println!("[Job {}] No shape object in server response", job_id);
    }
    
    // Save the modified drawing
    println!("[Job {}] Saving modified DXF to: {}", job_id, output_path);
    
    let output_file = File::create(output_path)?;
    let mut writer = BufWriter::new(output_file);
    drawing.save(&mut writer)?;
    
    println!("[Job {}] Test DXF processing complete", job_id);
    
    // Return a prototype completion response
    Ok(serde_json::json!({
        "status": "success",
        "message": "Test DXF processing completed",
        "input_file": input_path,
        "output_file": output_path,
        "text_modified": text_modified,
        "shape_processed": shape_processed
    }))
}
