use std::fs::OpenOptions;
use std::io::Write;

use chrono::Local;

pub fn log_writer(meg: &str) -> std::io::Result<()>{
    let now = Local::now();
    let mut file_open = OpenOptions::new();
        let mut f =file_open.append(true).create(true).open("test.log")?;
        let logs = format!("{}\n{:?}\n", meg, now.format("%Y-%m-%d %H:%M:%S"));
        let file = f.write_all(logs.as_bytes());
        file
}