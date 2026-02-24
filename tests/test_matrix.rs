use study::arrays::create_arrays::create_array;

#[test]
pub fn test_matrix(){
    let result = create_array(10, 5).unwrap();
    assert_eq!(10, result.row);
    assert_eq!(5, result.col);
    assert_eq!(50, result.data.len());
}