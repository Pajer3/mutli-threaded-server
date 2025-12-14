pub mod scraper;

use crate::engine::scraper::ScraperRes;

use core::error;
use std::{
    error::Error,
    io::{self, BufRead, BufReader, Write, Read},
    net::{TcpListener, TcpStream,},
    sync::{Arc, atomic::AtomicUsize},
    thread::{Thread, sleep},
};
use reqwest::Response;
use threadpool::ThreadPool;
use thiserror::Error;
use serde::Deserialize;

use crate::engine::scraper::run_scraper;

pub struct Engine;

#[derive(Deserialize)]
pub struct Output {
    success: bool,
    content: Vec<String>
}

#[derive(Debug, Error)]
pub enum ThreadError {
    #[error("Thread pool size cannot be zero")]
    ZeroPoolSize,
}

#[derive(Debug, Error)]
pub enum ScrapeError {
    #[error("An error occurred while scraping")]
    FailedScraper,
}

pub struct Request {
    pub request_line: String,
    pub headers: Vec<String>,
    pub body: Vec<u8>,
}

impl Engine {
    pub fn new() -> Result<TcpListener, io::Error> {
        TcpListener::bind("127.0.0.1:8080")
    }
}


pub async fn new_thread(pname: String, epool: usize) -> Result<ThreadPool, ThreadError> {
    if epool == 0 {
        return Err(ThreadError::ZeroPoolSize);
    }

    let pool = ThreadPool::with_name(pname, epool);
    Ok(pool)
}

pub async fn handle_stream(mut stream: TcpStream, url: String) -> Result<Output, ScrapeError> {
    let mut reader = BufReader::new(&mut stream);
    let mut buffer_line = String::new();

    reader
        .read_line(&mut buffer_line)
        .map_err(|_| ScrapeError::FailedScraper)?;

    if buffer_line.trim_end() == "POST / HTTP/1.1" {
        let scraper_res = run_scraper(&url)
            .await
            .map_err(|_| ScrapeError::FailedScraper)?;

        return Ok(Output {
            success: true,
            content: scraper_res.data, 
        });
    }

    Ok(Output {
        success: false,
        content: Vec::new(),
    })
}

