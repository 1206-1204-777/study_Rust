use std::{sync::{Arc, Mutex, RwLock}, thread};

fn main() {
    println!("collection test");
    let tes_vec = Arc::new(Mutex::new(10));
    let vec = vec![Arc::clone(&tes_vec), Arc::clone(&tes_vec)];
    println!("{:?}", vec);
    let vec_1 = &vec[0];
    let vec_2 = &vec[1];
    println!("vec_1:{:?} vec2:{:?}", vec_1, vec_2);

    {
        let mut data = vec_1.lock().unwrap();
        *data += 7850;
    }
    let a = *vec_1.lock().unwrap();
    let b = *vec_2.lock().unwrap();
    println!("a:{} b:{}", a, b);

    let share_vec = Arc::new(RwLock::new(vec![10, 20, 30]));
    let mut sv = vec![];
    {
        //書き込み処理
        let v_write = Arc::clone(&share_vec);
        let handle = thread::spawn(move || {
            let mut data = v_write.write().unwrap();
            data.push(100);
        });
        sv.push(handle);
    }

    {
        // 読み込み
        let v = Arc::clone(&share_vec);
        let handle = thread::spawn(move || {
            let data = v.read().unwrap();
            println!("{:?},",data);
        });
        sv.push(handle);
    }

    for _ in 0..share_vec.read().unwrap().len(){
        let v_read = Arc::clone(&share_vec);
        let handle = thread::spawn(move || {
            let data = v_read.read().unwrap();
            println!("{:?}", *data);
        });
        sv.push(handle);
    }

    for handle in sv{
        handle.join().unwrap();
    }

    let result = share_vec.read().unwrap();
    print!("{:?}", result);
}