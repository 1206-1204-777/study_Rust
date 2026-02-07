use crate::Matrix;
impl Matrix {
    pub fn new(rows: u32, cols: u32) -> Self {
        Self { rows, cols, total_elements: rows * cols }
    }
    pub fn add(matrix: &Matrix)->u32{
        matrix.cols + matrix.rows 
    }
}