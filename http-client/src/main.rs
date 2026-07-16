use http_body_util::{Empty, BodyExt};
use hyper::Request;
use hyper::body::Bytes;
use hyper::client::conn::http1::handshake;
use hyper::header::HOST;
use hyper::http::Method;
use hyper_util::rt::TokioIo;
use tokio::net::TcpStream;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stream = TcpStream::connect("127.0.0.1:3000").await?;

    let io = TokioIo::new(stream);

    let (mut sender, conn) = handshake(io).await?;

    tokio::spawn(async move {
        if let Err(e) = conn.await {
            eprintln!("{e}");
        }
    });

    let request = Request::builder()
        .uri("/")
        .method(Method::GET)
        .header(HOST, "127.0.0.1:3000")
        .body(Empty::<Bytes>::new())?;

    let response = sender.send_request(request).await?;
    println!("{}", response.status());

    let bytes = response.into_body().collect().await?.to_bytes();
    println!("{}", String::from_utf8(bytes.to_vec())?);

    let request2 = Request::builder()
    .uri("/hello")
    .method(Method::GET)
    .header(HOST, "127.0.0.1:3000")
    .body(Empty::<Bytes>::new())?;

    let response2 = sender.send_request(request2).await?;
    println!("Status: {}", response2.status());

    let bytes2 = response2.into_body().collect().await?.to_bytes();
    println!("Body: {}", String::from_utf8(bytes2.to_vec())?);

    Ok(())
}
