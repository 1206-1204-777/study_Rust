use crate::Matrix;

impl Matrix {
    
    pub fn sub(matrix: &Matrix) -> u32{
    matrix.rows - matrix.cols
}
}
