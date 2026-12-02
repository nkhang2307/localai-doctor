use localai_doctor::backend::{self, Backend, Connection};
use std::{io::{Read,Write},net::TcpListener,sync::atomic::AtomicBool,thread,time::Duration};
fn server(body: &'static str) -> (u16, thread::JoinHandle<String>) {
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();
    let port=listener.local_addr().unwrap().port();
    let worker=thread::spawn(move || {
        let (mut stream,_)=listener.accept().unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut buf=Vec::new(); let mut block=[0;4096];
        loop {
            let n=stream.read(&mut block).unwrap(); if n==0 { break; } buf.extend_from_slice(&block[..n]);
            if let Some(i)=buf.windows(4).position(|w|w==b"\r\n\r\n") {
                let header=String::from_utf8_lossy(&buf[..i]);
                let len=header.lines().find_map(|l|{let(k,v)=l.split_once(':')?;if k.eq_ignore_ascii_case("content-length"){v.trim().parse::<usize>().ok()}else{None}}).unwrap_or(0);
                if buf.len()>=i+4+len {break;}
            }
        }
        write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body).unwrap();
        String::from_utf8_lossy(&buf).into_owned()
    }); (port,worker)
}
#[test] fn discover_ollama() { let(port,worker)=server(r#"{"models":[{"name":"a:latest"},{"name":"a:latest"}]}"#);let c=Connection{backend:Backend::Ollama,port};assert_eq!(c.models().unwrap(),vec!["a:latest".to_string()]);assert!(worker.join().unwrap().starts_with("GET /api/tags ")); }
#[test] fn benchmark_openai() { let(port,worker)=server(r#"{"usage":{"completion_tokens":42},"choices":[]}"#);let c=Connection{backend:Backend::LmStudio,port};let r=backend::benchmark(&c,"test",64,1,&AtomicBool::new(false),|_|{}).unwrap();assert_eq!(r.runs[0].generated_tokens,Some(42));assert!(r.runs[0].decode_tps.is_none());let request=worker.join().unwrap();assert!(request.starts_with("POST /v1/chat/completions "));assert!(request.contains("\"max_tokens\":64")); }
#[test] fn cancelled_before_request() { let c=Connection{backend:Backend::Ollama,port:11434};let result=backend::benchmark(&c,"test",64,2,&AtomicBool::new(true),|_| panic!("unexpected run")).unwrap();assert!(result.cancelled);assert!(result.runs.is_empty()); }
