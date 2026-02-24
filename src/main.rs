use study::{arrays::create_arrays::create_array, logs::log_writer::*};
fn main() {
        /*エラーの学習 */
        // panic!("test erorr");
        match log_writer("ログの保存を実行"){
            Ok(_) => println!("ログを保存しました。"),
            Err(e) => eprintln!("ログの保存に失敗しました。{}", e)
        }
        match create_array(10, 6){
            Ok(a) => println!("行列：{:?}", a.data),
            Err(e) => eprintln!("ログの保存に失敗しました。{}", e)
        }
    }
