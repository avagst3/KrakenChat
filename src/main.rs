use std::sync::Arc;

use karkenhead::modules::{crypto::elliptic::EllipticCurve, data::{controllers::ws_server::start_server, repositories::{channels_repository::ChannelsRepository, user_channels_repository::UserChannelsRepository, users_repository::UserRepository}, services::db_service::DB}};
use num_bigint::BigUint;

#[tokio::main]
async fn main() {
    let db_service = &DB;
    let user_repository = Arc::new(UserRepository::new(&db_service));
    let user_channels_repository =Arc::new( UserChannelsRepository::new(&db_service));
    let channel_repository = Arc::new(ChannelsRepository::new(&db_service));
    
    let p_str = "69575975402786005864553127688744611604661904828030406215728078089795644535513";
    let p = BigUint::parse_bytes(p_str.as_bytes(), 10).expect("Invalid number");
    let a_str = "77137470383344516560613166384539316134292239140009963568904649332938228756063";
    let a = BigUint::parse_bytes(a_str.as_bytes(), 10).expect("Invalid number");
    let b_str = "99713242739354763113159387479883977482691262517713627594694599405659686601009";
    let b = BigUint::parse_bytes(b_str.as_bytes(), 10).expect("Invalid number");
    let address =String::from("127.0.0.1:2727");
    println!("---Init curve---");
    println!("p={}", p);
    println!("a={}", a);
    println!("b={}", b);
    println!("----------------");
    let curve = Arc::new(EllipticCurve::new(a, b, p));
    if let Err(e) = start_server(&address, user_repository, channel_repository, user_channels_repository, curve).await {
        eprintln!("Error while starting the server: {}",e);
    }
        
    
}