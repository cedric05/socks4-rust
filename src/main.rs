use std::{
    error::Error,
    net::{Ipv4Addr, SocketAddrV4},
};

use tokio::{
    self,
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

/*

1. Parse request


*/

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let addr = "127.0.0.1:3218";
    println!("listening on addr: {addr}");
    let listner = tokio::net::TcpListener::bind(addr).await?;
    loop {
        let (new_stream, addr) = listner.accept().await?;
        println!("new proxy request from {addr}");
        tokio::spawn(async move {
            // Process each socket concurrently.
            handle_sock(new_stream).await
        });
    }
}

async fn handle_sock(mut stream: TcpStream) {
    let mut buf = vec![0u8; 8];
    match stream.read_exact(&mut buf).await {
        Ok(_) => (),
        Err(_) => todo!("handle unable to read 4 bytes"),
    };
    if buf[0] != 4 {
        todo!("non valid proxy request version")
    }
    if buf[1] != 1 {
        todo!("current request only supports proxy, bind is not supported")
    }

    let port = (buf[2] as u16) * 256 + (buf[3] as u16);

    let ip = Ipv4Addr::new(buf[4], buf[5], buf[6], buf[7]);
    println!("proxying to {ip}:{port}");
    loop {
        let byte = match stream.read_u8().await {
            Ok(byte) => byte,
            Err(_) => todo!(),
        };
        if byte == 0 {
            break;
        }
    }

    let new_proxy_addr = SocketAddrV4::new(ip, port);
    let target_socket = match TcpStream::connect(new_proxy_addr).await {
        Ok(target_socket) => target_socket,
        Err(_) => todo!("handle unable to connect"),
    };

    let mut return_data = vec![0u8, 90, buf[2], buf[3], buf[4], buf[5], buf[6], buf[7]];
    let _ = stream.write_all(&mut return_data).await;

    proxy(target_socket, stream).await;
}

pub async fn proxy(s1: TcpStream, s2: TcpStream) {
    let (mut read_1, mut write_1) = tokio::io::split(s1);
    let (mut read_2, mut write_2) = tokio::io::split(s2);
    tokio::select! {
        _=tokio::io::copy(&mut read_1, &mut write_2)=>{},
        _=tokio::io::copy(&mut read_2, &mut write_1)=>{}
    }
    println!("closing connection");
}
