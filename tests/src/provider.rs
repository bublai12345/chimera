use alloy::providers::RootProvider;

pub fn create_provider() -> RootProvider {
    let reader_url = dotenv::var("READER_URL")
        .expect("No env READER_URL found")
        .parse()
        .expect("Invalid READER_URL");
    RootProvider::new_http(reader_url)
}
