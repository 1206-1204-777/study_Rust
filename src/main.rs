use study::tester::grep;
fn main() -> Result<(), ()> {
    // ファイルの読み込み
    let p = match std::fs::read("predict.txt") {
        Ok(content) => content,
        Err(_) => {
            eprintln!("エラー: predict.txt が見つかりません。");
            return Err(());
        }
    };

    // grepの実行と結果のチェック
    match grep(&p) {
        Ok(result) => {
            println!("--- 解析成功 ---");
            println!("単語リスト: {:?}", &result.0);
            println!("メモリ配置: {:p}", &result.1.data);
            println!("--- 終了 ----");
            Ok(())
        }
        Err(e) => {
            // エラー内容を表示
            eprintln!("動作できません: {}", e);
            Err(())
        }
    }
}