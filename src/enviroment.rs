use std::env;

// mongodb url
pub fn mongodb_url() -> String {
    env::var("KORE_MONGODB_URL").expect("Mongo service URL not specified")
}

// Server addrs
pub fn build_address_http() -> String {
    env::var("KORE_MONGODB_HTTP_ADDRESS").unwrap_or("0.0.0.0:3000".to_owned())
}
