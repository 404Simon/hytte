use std::error::Error;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn server() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hytte-server"));
    command
        .env("HYTTE_BIND", "127.0.0.1:0")
        .env_remove("HYTTE_LOG")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

#[test]
fn answers_health_checks_until_terminated() -> Result<(), Box<dyn Error>> {
    let mut server = Server(server().spawn()?);
    let logs = BufReader::new(server.0.stdout.take().ok_or("no stdout")?);
    let address = logs
        .lines()
        .map_while(Result::ok)
        .find_map(|line| Some(line.split_once("listening on http://")?.1.to_owned()))
        .ok_or("the server never listened")?;

    let mut stream = TcpStream::connect(&address)?;
    write!(
        stream,
        "GET /api/v1/healthz HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
    )?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    assert!(response.starts_with("HTTP/1.1 204 "), "{response}");

    let sent = Command::new("kill")
        .arg(server.0.id().to_string())
        .status()?;
    assert!(sent.success());
    assert!(server.0.wait()?.success());
    Ok(())
}

#[test]
fn refuses_to_start_with_invalid_settings() -> Result<(), Box<dyn Error>> {
    for (name, value) in [("HYTTE_BIND", "nowhere"), ("HYTTE_LOG", "hytte=loud")] {
        let output = server().env(name, value).output()?;
        assert!(!output.status.success());
        let error = String::from_utf8(output.stderr)?;
        assert!(error.contains(name) && error.contains(value), "{error}");
    }
    Ok(())
}
