use std::sync::Arc;

use karkenhead::modules::{crypto::elliptic::{self, EllipticCurve}, data::{controllers::ws_server::start_server, repositories::{channels_repository, user_channels_repository, users_repository}, services::db_service}};
use num_bigint::BigUint;

#[tokio::main]
async fn main() {
    let curve = init_curve(
        "69575975402786005864553127688744611604661904828030406215728078089795644535513",
        "77137470383344516560613166384539316134292239140009963568904649332938228756063",
        "99713242739354763113159387479883977482691262517713627594694599405659686601009");
    let shared_curve = Arc::new(curve);
}

fn init_curve(p_str:&'static str, a_str:&'static str, b_str:&'static str) -> EllipticCurve {
    let p = BigUint::parse_bytes(p_str.as_bytes(), 10).expect("Invalid number");
    let a = BigUint::parse_bytes(a_str.as_bytes(), 10).expect("Invalid number");
    let b = BigUint::parse_bytes(b_str.as_bytes(), 10).expect("Invalid number");
    println!("---INIT CURVE---");
    println!("p={}", p);
    println!("a={}", a);
    println!("b={}", b);
    println!("-----------------");
    elliptic::EllipticCurve::new(a, b, p)
}