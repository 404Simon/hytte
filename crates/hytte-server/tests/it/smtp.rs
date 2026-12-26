use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use mail_parser::MessageParser;

pub struct Mail {
    pub to: String,
    pub subject: String,
    pub body: String,
}

impl Mail {
    pub fn token(&self, page: &str) -> &str {
        let link = format!("https://example.org/hytte/{page}#");
        self.body
            .lines()
            .find_map(|line| line.strip_prefix(&link))
            .unwrap()
    }
}

pub struct Inbox {
    pub smtp_url: String,
    mails: Receiver<Mail>,
}

impl Inbox {
    pub fn open() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let smtp_url = format!("smtp://{}", listener.local_addr().unwrap());
        let (sender, mails) = channel();
        thread::spawn(move || {
            for stream in listener.incoming() {
                receive(stream.unwrap(), &sender);
            }
        });
        Self { smtp_url, mails }
    }

    pub fn next(&self) -> Mail {
        self.mails.recv_timeout(Duration::from_secs(10)).unwrap()
    }

    pub fn is_empty(&self) -> bool {
        self.mails.try_recv().is_err()
    }
}

fn receive(mut stream: TcpStream, mails: &Sender<Mail>) {
    let mut lines = BufReader::new(stream.try_clone().unwrap())
        .lines()
        .map_while(Result::ok);
    let mut reply = |text: &str| stream.write_all(format!("{text}\r\n").as_bytes()).unwrap();
    reply("220 test");
    while let Some(command) = lines.next() {
        if command == "DATA" {
            reply("354 go ahead");
            let message: Vec<_> = lines.by_ref().take_while(|line| line != ".").collect();
            mails.send(parse(&message.join("\r\n"))).unwrap();
        }
        reply("250 ok");
    }
}

fn parse(message: &str) -> Mail {
    let message = MessageParser::default().parse(message).unwrap();
    Mail {
        to: message
            .to()
            .and_then(|to| to.first()?.address())
            .unwrap()
            .to_owned(),
        subject: message.subject().unwrap().to_owned(),
        body: message.body_text(0).unwrap().into_owned(),
    }
}
