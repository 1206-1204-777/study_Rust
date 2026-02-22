    fn main() {
        /*式についての学習 */
        enum Test {
            Test{x: u32, y: i32}
        }
        let y = Test::Test { x: 10, y: -6 };
        if let Test::Test { x: 10, y: -6 }  = y{
        println!("OK!");
        }else {
            println!("NO");
        };
    }
