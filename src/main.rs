use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6379").await?;
    println!("server started");
    loop {
        let (_socket, addr) = listener.accept().await?;

        println!("{}", addr);
    }
}
