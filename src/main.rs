use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6379").await?;
    println!("server started");

    loop {
        //accept connection
        let (mut socket, addr) = listener.accept().await?;

        //spawn task
        tokio::spawn(async move {
            let mut buffer = [0u8; 1024];

            println!("socket : {:?}", socket);
            println!("{}", addr);

            loop {
                // Read incoming bytes
                let n = match socket.read(&mut buffer).await {
                    Ok(0) => {
                        println!("Client disconnected: {}", addr);
                        break;
                    }
                    Ok(n) => n,
                    Err(e) => {
                        eprintln!("Failed to read from {}: {}", addr, e);
                        break;
                    }
                };

                // Process only the bytes received
                println!("Received: {:?}", &buffer[..n]);
            }
        });
    }
}
