use teloxide::{prelude::*, update_listeners::webhooks};
mod handlers;
use handlers::{inline_query_handler, message_handler};
mod error_handlers;
use error_handlers::TracingErrorHandler;
use std::env;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn handle_client(mut stream: TcpStream) {
    println!("New connection from {}", stream.peer_addr().unwrap());
    let mut buffer = [0; 512];
    let request = stream.read(&mut buffer); // ignore request entirely
    println!("Request: {:?}", request);

    let response = "HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nOK!";
    let _ = stream.write_all(response.as_bytes());
}

fn main() {
    let port = env::var("PORT").unwrap_or_else(|_| "8000".to_string());
    let addr = format!("0.0.0.0:{}", port);

    println!("Listening on {}", addr);

    let listener = TcpListener::bind(&addr).expect("Failed to bind port");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => handle_client(stream),
            Err(e) => eprintln!("Connection failed: {}", e),
        }
    }
}

#[tokio::main]
async fn main2() {
    let subscriber = tracing_subscriber::FmtSubscriber::new();
    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    let bot = Bot::from_env();
    let assets_url = std::env::var("ASSETS_URL").expect("ASSETS_URL must be set");

    let port: u16 = std::env::var("PORT")
        .expect("PORT env variable is not set")
        .parse()
        .expect("PORT env variable value is not an integer");
    let addr = ([127, 0, 0, 1], port).into();
    let webhook_url = std::env::var("WEBHOOK_URL").expect("WEBHOOK_URL env variable is not set");
    let url = webhook_url.parse().unwrap();
    let listener = webhooks::axum(bot.clone(), webhooks::Options::new(addr, url))
        .await
        .expect("Couldn't setup webhook");

    let handler = dptree::entry()
        .branch(Update::filter_message().endpoint(message_handler))
        .branch(Update::filter_inline_query().endpoint(inline_query_handler));

    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![assets_url])
        .enable_ctrlc_handler()
        .build()
        .dispatch_with_listener(
            listener,
            TracingErrorHandler::with_custom_text("Webhook error"),
        )
        .await;
}
