mod engine;

use engine::{
    Engine, new_thread
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = Engine::new()?; 

    for stream in listener.incoming() {
        let thread_name = "worker".to_string();
        new_thread(thread_name, 1).await?;        
    }
    Ok(())
}