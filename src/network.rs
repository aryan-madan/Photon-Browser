use std::error::Error;

pub fn pull(url: &str) -> Result<String, Box<dyn Error>> {
    // timeout and error handling
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;
    
    let response = client.get(url).send()?;
    let text = response.text()?;
    Ok(text)
}