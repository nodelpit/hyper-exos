use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Full, Empty};
use hyper::body::{Bytes, Incoming};
use hyper::http::{Method, StatusCode};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

async fn handler(
    req: Request<Incoming>,
) -> Result<Response<BoxBody<Bytes, hyper::Error>>, hyper::Error> {
    let method = req.method();
    let path = req.uri().path();

    let res = match (path, method) {
        ("/", &Method::GET) => Response::new(
            Full::new(Bytes::from("A - OK"))
                .map_err(|never| match never {})
                .boxed(),
        ),

        ("/hello", &Method::GET) => Response::new(
            Full::new(Bytes::from("B - OK"))
                .map_err(|never| match never {})
                .boxed(),
        ),

        ("/echo", &Method::POST) => {
            let body = req.into_body();
            let bytes = body.collect().await?.to_bytes();
            Response::new(Full::new(bytes).map_err(|never| match never {}).boxed())
        }

        ("/health", &Method::GET) => {
            let mut response = Response::new(
                Empty::<Bytes>::new()
                    .map_err(|never| match never {})
                    .boxed()
            );
            *response.status_mut() = StatusCode::NO_CONTENT;
            response
        }

        ("/", _) | ("/hello", _) | ("/echo", _) | ("/health", _) => {
            let mut response = Response::new(
                Full::new(Bytes::from("Method not allowed"))
                    .map_err(|never| match never {})
                    .boxed(),
            );
            *response.status_mut() = StatusCode::METHOD_NOT_ALLOWED;
            response
        }

        _ => {
            let mut response = Response::new(
                Full::new(Bytes::from("Not Found"))
                    .map_err(|never| match never {})
                    .boxed(),
            );
            *response.status_mut() = StatusCode::NOT_FOUND;
            response
        }
    };
    Ok(res)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:3000").await?;

    loop {
        let (stream, _addr) = listener.accept().await?;
        let io = TokioIo::new(stream);

        tokio::spawn(async move {
            if let Err(e) = http1::Builder::new()
                .serve_connection(io, service_fn(handler))
                .await
            {
                eprintln!("Erreur durant la connexion: {e}");
            }
        });
    }
}
