use std::{net::{TcpListener, TcpStream,}, thread::{Thread, sleep}};
use threadpool::ThreadPool;
use std::io::{Read, Write};
use std::error::Error;
use thiserror::Error;

pub struct Engine;

#[derive(Debug, Error)]
pub enum ThreadError {
    #[error("Thread pool size cannot be zero")]
    ZeroPoolSize,
}


impl Engine {
    pub fn new() -> TcpListener {
        TcpListener::bind("127.0.0.1:8080").unwrap()
    }
}


pub fn new_thread(pname: String, epool: usize) -> Result<ThreadPool, ThreadError> {
    if epool == 0 {
        return Err(ThreadError::ZeroPoolSize);
    }

    let pool = ThreadPool::with_name(pname, epool);
    Ok(pool)
}