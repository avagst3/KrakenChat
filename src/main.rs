

use karkenhead::modules::crypto::crypto::get_rand_big_uint;
// #[tokio::main]
// async fn main() {
    
// }
use num_bigint::BigUint;
use cocoon::MiniCocoon;
use base64::encode;
use base64::decode;
use num_traits::FromPrimitive;
use karkenhead::modules::crypto::elliptic;
use karkenhead::modules::crypto::crypto::derive_key;

fn main() {
    let p_str = "69575975402786005864553127688744611604661904828030406215728078089795644535513";
    let p = BigUint::parse_bytes(p_str.as_bytes(), 10).expect("Invalid number");
    let a_str = "77137470383344516560613166384539316134292239140009963568904649332938228756063";
    let a = BigUint::parse_bytes(a_str.as_bytes(), 10).expect("Invalid number");
    let b_str = "99713242739354763113159387479883977482691262517713627594694599405659686601009";
    let b = BigUint::parse_bytes(b_str.as_bytes(), 10).expect("Invalid number");
    println!("p={}", p);
    println!("a={}", a);
    println!("b={}", b);
    let Gx_str = "40455016045274354558786913740346415152577205134457904349893168246228130477986";
    let Gy_str = "59843187096420954265061232259424777516499019789203856860384663025553505587502";
    
    let Gx = BigUint::parse_bytes(Gx_str.as_bytes(), 10).expect("Invalid number");
    let Gy = BigUint::parse_bytes(Gy_str.as_bytes(), 10).expect("Invalid number");
    let G = elliptic::Point::new(Gx, Gy);
    G.print();
    let curve = elliptic::EllipticCurve::new(a, b, p);
    curve.print();
    let a = get_rand_big_uint(128);
    let b = get_rand_big_uint(128);
    let A = curve.scalar_multiply(&G, &a);
    let B = curve.scalar_multiply(&G, &b);
    
    let Ka = curve.scalar_multiply(&B, &a);
    let Kb = curve.scalar_multiply(&A, &b);
    println!("kax={}", Ka.x());
    let key = derive_key(Ka.x());
    println!("{:?}", key);
    let mut cocoon = MiniCocoon::from_key(&key, &[0; 32]);
    let mut data = "my secret data".to_owned().into_bytes();
    let detached_prefix = cocoon.encrypt(&mut data).unwrap();
    println!("{:?}", data);
    println!("{:?}", detached_prefix);
    cocoon.decrypt(&mut data, &detached_prefix);
    println!("{}", String::from_utf8_lossy(&data));
}