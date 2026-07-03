use std::{
    fs,
    io::{BufRead, BufReader, Result, Write},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};

fn main()-> Result<()> {
    let addr = "127.0.0.1:7878";
    let thread_pool = ThreadPool::build(16).unwrap();

    TcpListener::bind(addr)
        .unwrap()
        .incoming()
        .map(|stream| stream.unwrap())
        .for_each(|stream| {
            thread_pool.execute(|| handle_connection(stream));
        });

    Ok();
}
