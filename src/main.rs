use serde::Deserialize;
use std::time::Instant;
use std::collections::HashMap;

pub type CountryId = Vec<CountryIdElement>;

#[derive(Debug, Deserialize)]
pub struct CountryIdElement {
    #[serde(rename = "id")]
    id: i32,
    
    #[serde(rename = "name")]
    name: String,
}

pub type CountryList = Vec<CountryListElement>;

#[derive(Debug, Deserialize)]
pub struct CountryListElement {
    #[serde(rename = "hostname")]
    hostname: String,
}

#[tokio::main]
async fn countryname () -> Vec<CountryIdElement> {
    let urll = "https://api.nordvpn.com/v1/servers/countries";
    let client = reqwest::Client::new();
    let response = client
        .get(urll)
        // confirm the request using send()
        .send()
        .await
        // the rest is the same!
        .unwrap()
        .json::<CountryId>()
        .await;
    response.unwrap()
}
#[tokio::main]
async fn countrylistsp(did: &i32) -> Vec<CountryListElement> {
    let surl = "https://api.nordvpn.com/v1/servers/recommendations?filters[servers_groups]=15&filters[country_id]=";
    let jdid:&str= &did.to_string().to_owned();
    let jdlst:&str= "&filters[servers_technologies][indentifier]=ikev2&limit=1";    
    let urll = surl.to_owned()+jdid +jdlst;
    let client = reqwest::Client::new();
    let response = client
        .get(urll)
        // confirm the request using send()
        .send()
        .await
        // the rest is the same!
        .unwrap()
        .json::<CountryList>()
        .await;
    response.unwrap()
}

fn main() {
    let lsdat = countryname();
    let mut listhost = HashMap::new();
    let start = Instant::now();
    for id in &lsdat{
        for hostname in countrylistsp(&id.id) {
	    listhost.insert(
		&id.name,
		hostname.hostname.to_owned());	
	    println!("{:?} {:?}",&id.id,hostname.hostname);
	}
    }
    let duration = start.elapsed();
    println!("Time elapsed in expensive_function() is: {:?}", duration);
    println!("{:?}",listhost);
}
