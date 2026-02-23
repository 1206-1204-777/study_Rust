use study::log_writer::*;
fn main() {
        /*エラーの学習 */
        // panic!("test erorr");
        match log_writer("ログの保存を実行"){
            Ok(_) => println!("ログを保存しました。"),
            Err(e) => eprintln!("ログの保存に失敗しました。{}", e)
        }
    }
