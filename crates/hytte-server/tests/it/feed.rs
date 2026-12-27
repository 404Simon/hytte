use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

pub struct Feed {
    port: u16,
    answer: Arc<Mutex<String>>,
    requests: Arc<Mutex<usize>>,
}

impl Feed {
    pub fn open(events: &str) -> Self {
        let listener = TcpListener::bind("0.0.0.0:0").unwrap();
        let feed = Self {
            port: listener.local_addr().unwrap().port(),
            answer: Arc::default(),
            requests: Arc::default(),
        };
        feed.set(events);
        let (answer, requests) = (feed.answer.clone(), feed.requests.clone());
        thread::spawn(move || {
            for stream in listener.incoming() {
                *requests.lock().unwrap() += 1;
                respond(stream.unwrap(), &answer.lock().unwrap());
            }
        });
        feed
    }

    pub fn address(&self) -> String {
        self.address_on("127.0.0.1")
    }

    pub fn address_on(&self, host: &str) -> String {
        format!("http://{host}:{}/timetable.ics", self.port)
    }

    pub fn set(&self, events: &str) {
        self.answer_with(
            "200 OK",
            &format!("BEGIN:VCALENDAR\r\n{events}END:VCALENDAR\r\n"),
        );
    }

    pub fn answer_with(&self, status: &str, body: &str) {
        self.answer_exactly(format!(
            "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        ));
    }

    pub fn redirect_to(&self, address: &str) {
        self.answer_exactly(format!(
            "HTTP/1.1 302 Found\r\nConnection: close\r\nContent-Length: 0\r\nLocation: {address}\r\n\r\n"
        ));
    }

    pub fn requests(&self) -> usize {
        *self.requests.lock().unwrap()
    }

    fn answer_exactly(&self, answer: String) {
        *self.answer.lock().unwrap() = answer;
    }
}

fn respond(mut stream: TcpStream, answer: &str) {
    let request = BufReader::new(stream.try_clone().unwrap());
    for line in request.lines().map_while(Result::ok) {
        if line.is_empty() {
            break;
        }
    }
    drop(stream.write_all(answer.as_bytes()));
}
