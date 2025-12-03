pub fn pull(url: &str) -> String {
    reqwest::blocking::get(url).unwrap().text().unwrap()
}
