use std::fs;
use std::io::BufRead;
use std::io::BufReader;
use std::io::Write;
use std::net::TcpListener;
use std::net::TcpStream;

fn fill_in_response(status: &str, body: &str, contenttype: &str) -> String {
    let response = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
        status,
        contenttype,
        body.len(),
        body
    );

    return response;
}

fn handle_connection(mut stream: TcpStream) {
    let buff_reader = BufReader::new(&mut stream);
    let mut lines = buff_reader.lines();
    let request_line = lines.next().unwrap().unwrap();

    let mut status = "404 NOT FOUND";
    let mut filename = String::from("404.html");

    for line in lines {
        let line = line.unwrap();
        if line.is_empty() {
            break;
        }
    }

    let path = request_line.split_whitespace().nth(1).unwrap();
    let wanted = if path == "/" {
        String::from("index.html")
    } else {
        format!("{}.html", &path[1..])
    };

    for entry in fs::read_dir(".").unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy().to_string();

        if name == wanted {
            status = "200 OK";
            filename = name;
        }
    }

    let body = fs::read_to_string(&filename).unwrap();
    let response = fill_in_response(status, &body, "text/html");

    stream.write_all(response.as_bytes()).unwrap();
}

fn main() {
    println!("Opening a listener on port 8001");
    let listener = TcpListener::bind(("127.0.0.1", 8001)).unwrap();
    println!("Listening - 127.0.0.1:8001");
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        handle_connection(stream);
    }
}
