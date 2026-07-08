use tiny_http::{Response, Server};

fn main() {
    // Hardcoded literal port, no env read.
    let server = Server::http("0.0.0.0:8080").unwrap();
    println!("Listening on :8080 (hardcoded)");
    for req in server.incoming_requests() {
        let _ = req.respond(Response::from_string("rust-port-none up\n"));
    }
}
