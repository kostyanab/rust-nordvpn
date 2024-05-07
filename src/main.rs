use serde::Deserialize;
use std::time::Instant;
use std::collections::BTreeMap;
use std::fs;
use std::fs::{File,OpenOptions};

pub type CountryId = Vec<CountryIdElement>;

#[derive(Debug, Deserialize)]
pub struct CountryIdElement {
    #[serde(rename = "id")]
    id: i32,
    
    #[serde(rename = "name")]
    name: String,
}

pub type CountryEuroName = Vec<CountryEuroNameElement>;

#[derive(Debug, Deserialize)]
pub struct CountryEuroNameElement {
	name: String,
	code: String,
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
	let dataeuro = fs::read_to_string("euro-countries.json").expect("Unable to read file");
	let jsoneuro: CountryEuroName = serde_json::from_str(&dataeuro).expect("JSON was not well-formatted");	
    let mut listhost = BTreeMap::new();
    let start = Instant::now();
    let f = File::create("hostlist.json").expect("Unable to create file");
    let _file = OpenOptions::new().write(true).truncate(true).open("hostlist.json");

	for eid in &jsoneuro {	
		for id in &lsdat {
			if &id.name == &eid.name {
				for hostname in &countrylistsp(&id.id) {
					listhost.insert(
						&id.name,
						hostname.hostname.to_owned());	
		    			println!("{:?} {:?}",&id.name,&hostname.hostname);
				}
		}
	}
}
	
//    for id in &lsdat{
//        for hostname in countrylistsp(&id.id) {
//	    listhost.insert(
//		&id.name,
//		hostname.hostname.to_owned());	
//	    println!("{:?} {:?}",&id.name,&hostname.hostname);
//		println!("{:?}",&id.name);
//	}
//    }
    let duration = start.elapsed();
    println!("Save to file hostlist.json");
    let _ = serde_json::to_writer(f, &listhost);
    println!("Done! Get time is: {:?}", duration); 
}
