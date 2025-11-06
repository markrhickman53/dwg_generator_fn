use base64::{Engine as _, engine::general_purpose};
use std::io::{Cursor, Read};

// Decode base64
let zip_data = general_purpose::STANDARD.decode(preprocessed_shapes)?;

// Extract JSON from ZIP
let cursor = Cursor::new(zip_data);
let mut archive = zip::ZipArchive::new(cursor)?;
let mut file = archive.by_index(0)?;

let mut json_data = String::new();
file.read_to_string(&mut json_data)?;

// Deserialize directly to your DxfData struct
let dxf_data: DxfData = serde_json::from_str(&json_data)?;

// Now you have the preprocessed shapes ready to use!
// - Already sorted by size
// - Already rotated for optimal orientation
// - Already translated to origin
