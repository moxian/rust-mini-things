use reqwest::{Method, blocking::Client};
use std::io::Read;
use std::sync::{Arc, Mutex, Condvar};
use std::time::Duration;

fn listen_action(storage: Arc<Mutex<String>>, ) {
    let listener = std::net::TcpListener::bind("0.0.0.0:8810").unwrap();
    let (mut stream, _) = listener.accept().unwrap();
    let mut buf = vec![0; 1024];
    let len = stream.read(&mut buf).unwrap();
    let s = core::str::from_utf8(&buf[..len]).unwrap();
    *storage.lock().unwrap() = s.to_string();
    // done.notify_one();
}

fn make_call(){
    let _was_ok = Client::new()
        .request(Method::GET, "http://127.0.0.1:8810/hello")
        .send()
        .is_ok();
    // std::thread::sleep(Duration::from_millis(50));
    // done.notify_one()
}
// fn wait(){
//     std::thread::sleep(Duration::from_millis(500));
//     done.notify_one()
// }

fn main() {
    let req_store = Arc::new(Mutex::<String>::new("".into()));
    let req_store_clone = req_store.clone();
    // let done = Arc::new(Condvar::new());
    // let done_c = done.clone();
    std::thread::spawn(move || listen_action(req_store_clone ));
    // let  = done.clone();
    std::thread::spawn(|| make_call());
    // let  = done.clone();
    // std::thread::spawn(|| wait());
    // make_call();
    std::thread::yield_now();
    let mut req = "".to_string();
    for _ in 0..20{
        req = req_store.lock().unwrap().clone();
        if req != ""{
            break
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // println!("ok = {}", was_ok);
    // let req = req_store.lock().unwrap().clone();
    eprintln!("{:?}", req);
    if req == "GET /hello HTTP/1.1\r\naccept: */*\r\nhost: 127.0.0.1:8810\r\n\r\n"{
        eprintln!("request was good");
    } else {
        eprintln!("request was BAD");
        eprintln!("was: {:?}", req);
    }
}
