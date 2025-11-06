use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolylineVertex {
    pub x: f64,
    pub y: f64,
    pub bulge: f64,
    pub start_width: f64,
    pub end_width: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolylineData {
    pub vertices: Vec<PolylineVertex>,
    pub is_closed: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CircleData {
    pub center: Point,
    pub radius: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Shape {
    Polyline(PolylineData),
    Circle(CircleData),
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DxfData {
    pub shapes: Vec<Shape>,
}
