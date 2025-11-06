mod dwg_generator;
mod test_dxf;

use serde::{Serialize, Deserialize};
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use tokio::time::{sleep, Duration};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ServerResponse {
    pub job: JobData,
    #[serde(default)]
    pub panelizer: Option<serde_json::Value>,
    #[serde(default)]
    pub solution: Option<serde_json::Value>,
    #[serde(default)]
    pub shape: Option<serde_json::Value>,
    #[serde(default)]
    pub selected_count: Option<serde_json::Value>,
    #[serde(default)]
    pub dxf_out: Option<serde_json::Value>,
    #[serde(default)]
    pub selected: Option<serde_json::Value>,
    #[serde(default)]
    pub baseline: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JobData {
    pub id: u64,
    // Add other fields as needed based on actual job structure
    #[serde(flatten)]
    pub data: serde_json::Value,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CompletionResponse {
    pub id: u64,
    pub pdf_id: serde_json::Value,
}

async fn process_job(server_response: ServerResponse, host: String) {
    let job_id = server_response.job.id;
    println!("\n[Job {}] Starting processing...", job_id);
    
    // Log received full server response to stdout
    println!("[Job {}] Received server response:", job_id);
    if let Ok(json) = serde_json::to_string_pretty(&server_response) {
        println!("{}", json);
    }
    
    // Call test_dxf module with full server response (for testing)
    // To use the real dwg_generator, uncomment the line below and comment out the test_dxf line
    // match dwg_generator::process_dwg_job(server_response.clone()).await {
    match test_dxf::process_test_dxf_job(server_response.clone()).await {
        Ok(pdf_id) => {
            println!("[Job {}] DXF test processing complete", job_id);
            
            // Create completion response
            let completion_response = CompletionResponse {
                id: job_id,
                pdf_id,
            };
            
            // POST completion response to server
            let client = reqwest::Client::new();
            match client.post(&host)
                .json(&completion_response)
                .send()
                .await
            {
                Ok(resp) => println!("[Job {}] Server notified: {}", job_id, resp.status()),
                Err(e) => eprintln!("[Job {}] Failed to notify server: {}", job_id, e),
            }
        }
        Err(e) => eprintln!("[Job {}] Processing error: {}", job_id, e),
    }
}

async fn poll_for_jobs(host: String) {
    let running_jobs = Arc::new(AtomicUsize::new(0));
    let max_jobs = 3;
    
    loop {
        let current_jobs = running_jobs.load(Ordering::SeqCst);
        
        if current_jobs >= max_jobs {
            // Wait before checking again
            sleep(Duration::from_millis(100)).await;
            continue;
        }
        
        // Poll for a job (GET with no arguments)
        let response = match reqwest::get(&host).await {
            Ok(resp) => resp,
            Err(e) => {
                eprintln!("Error polling server: {}", e);
                sleep(Duration::from_secs(5)).await;
                continue;
            }
        };
        
        if response.status().is_success() {
            match response.json::<ServerResponse>().await {
                Ok(server_response) => {
                    let job_id = server_response.job.id;
                    println!("Received job: {}", job_id);
                    
                    // Send GET request with id parameter to claim the job
                    let claim_url = format!("{}?id={}", host, job_id);
                    println!("Claiming job with URL: {}", claim_url);
                    match reqwest::get(&claim_url).await {
                        Ok(resp) => println!("Job {} claimed, status: {}", job_id, resp.status()),
                        Err(e) => eprintln!("Failed to claim job {}: {}", job_id, e),
                    }
                    
                    // Increment running jobs counter
                    running_jobs.fetch_add(1, Ordering::SeqCst);
                    
                    // Spawn async task to process job
                    let host_clone = host.clone();
                    let jobs_counter = Arc::clone(&running_jobs);
                    tokio::spawn(async move {
                        process_job(server_response, host_clone).await;
                        jobs_counter.fetch_sub(1, Ordering::SeqCst);
                    });
                    
                    // Immediately poll for next job (don't sleep)
                    continue;
                }
                Err(_) => {
                    // No job available, wait 5 seconds
                    sleep(Duration::from_secs(5)).await;
                }
            }
        } else {
            // Server error or no job, wait 5 seconds
            sleep(Duration::from_secs(5)).await;
        }
    }
}

#[tokio::main]
async fn main() {
    // Get server host from environment variable
    let host = std::env::var("dwg_host")
        .unwrap_or_else(|_| {
            eprintln!("Warning: dwg_host environment variable not set, using default");
            "http://localhost:3000".to_string()
        });
    
    println!("Starting DWG generator job polling mode...");
    println!("Polling server: {}", host);
    println!("Max concurrent jobs: 3");
    
    poll_for_jobs(host).await;
}
