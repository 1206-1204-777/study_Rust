use crate::TestArray;

pub fn create_array(row: usize, col: usize) -> std::io::Result<TestArray>{
    let size: usize = row * col;
    let data = vec![0f32; size];
    Ok(TestArray{row: row, col: col, data: data})
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn create_test(){
        let result = create_array(5, 2).unwrap();
        assert_eq!(5, result.row);
        assert_eq!(2, result.col);
        assert_eq!(10, result.data.len());
            

    }
}