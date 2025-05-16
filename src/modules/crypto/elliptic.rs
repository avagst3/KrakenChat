use num_bigint::{BigInt, BigUint, ToBigInt};
use num_traits::{One, Zero};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Point {
    pub x: BigUint,
    pub y: BigUint,
}

impl Point {
    pub fn new(x: BigUint, y: BigUint) -> Self {
        Point { x, y }
    }

    pub fn xy(&self) -> (BigUint, BigUint) {
        (self.x.clone(), self.y.clone())
    }
    pub fn x(&self) -> BigUint {
        self.x.clone()
    }
    pub fn y(&self) -> BigUint {
        self.y.clone()
    }

    pub fn print(&self) {
        println!("{},{}", self.x.clone(), self.y.clone());
    }

    pub fn identity() -> Self {
        Point {
            x: BigUint::zero(),
            y: BigUint::zero(),
        }
    }
}

#[derive(Debug)]
pub struct EllipticCurve {
    a: BigUint,
    b: BigUint,
    p: BigUint,
}

impl EllipticCurve {
    pub fn new(a: BigUint, b: BigUint, p: BigUint) -> Self {
        EllipticCurve { a, b, p }
    }

    pub fn is_on_curve(&self, point: &Point) -> bool {
        if point == &Point::identity() {
            return true;
        }
        let x3 = &point.x * &point.x * &point.x % &self.p;
        let ax = &self.a * &point.x % &self.p;
        let rhs = (x3 + ax + &self.b) % &self.p;
        let lhs = &point.y * &point.y % &self.p;
        lhs == rhs
    }

    pub fn add_points(&self, p1: &Point, p2: &Point) -> Point {
        if p1 == p2 {
            return self.double_point(p1);
        }

        if p1 == &Point::identity() {
            return p2.clone();
        }

        if p2 == &Point::identity() {
            return p1.clone();
        }

        if p1.x == p2.x {
            return Point::identity();
        }

        let delta_y = mod_sub(&p2.y, &p1.y, &self.p);
        let delta_x = mod_sub(&p2.x, &p1.x, &self.p);
        let inv_delta_x = mod_inverse(&delta_x, &self.p);
        let lambda = (delta_y * inv_delta_x) % &self.p;

        let lambda_sq = (&lambda * &lambda) % &self.p;
        let x3 = mod_sub(&lambda_sq, &p1.x, &self.p);
        let x3 = mod_sub(&x3, &p2.x, &self.p);

        let x_diff = mod_sub(&p1.x, &x3, &self.p);
        let y3 = (lambda * x_diff) % &self.p;
        let y3 = mod_sub(&y3, &p1.y, &self.p);

        Point::new(x3, y3)
    }

    pub fn double_point(&self, p: &Point) -> Point {
        if p.y.is_zero() {
            return Point::identity();
        }

        let numerator = (BigUint::from(3u32) * &p.x * &p.x + &self.a) % &self.p;
        let denominator = (BigUint::from(2u32) * &p.y) % &self.p;
        let inv_denominator = mod_inverse(&denominator, &self.p);
        let lambda = (numerator * inv_denominator) % &self.p;

        let lambda_sq = (&lambda * &lambda) % &self.p;
        let two_x = (BigUint::from(2u32) * &p.x) % &self.p;
        let x3 = mod_sub(&lambda_sq, &two_x, &self.p);

        let x_diff = mod_sub(&p.x, &x3, &self.p);
        let y3 = (lambda * x_diff) % &self.p;
        let y3 = mod_sub(&y3, &p.y, &self.p);

        Point::new(x3, y3)
    }

    pub fn scalar_multiply(&self, p: &Point, k: &BigUint) -> Point {
        let mut result = Point::identity();
        let mut base = p.clone();
        let mut k = k.clone();

        while k > BigUint::zero() {
            if &k % 2u32 == BigUint::one() {
                result = self.add_points(&result, &base);
            }
            base = self.double_point(&base);
            k >>= 1;
        }

        result
    }

    pub fn print(&self) {
        println!(
            "Elliptic Curve defined by y^2 = x^3 + {}*x + {} (mod {})",
            self.a, self.b, self.p
        );
    }
}

fn mod_sub(a: &BigUint, b: &BigUint, modulus: &BigUint) -> BigUint {
    if a >= b {
        (a - b) % modulus
    } else {
        (modulus - (b - a)) % modulus
    }
}

fn mod_inverse(a: &BigUint, m: &BigUint) -> BigUint {
    let zero = BigInt::zero();
    let one = BigInt::one();

    let mut t = zero.clone();
    let mut new_t = one.clone();
    let mut r = m.to_bigint().unwrap();
    let mut new_r = a.to_bigint().unwrap();

    while new_r != zero {
        let quotient = &r / &new_r;

        let temp_t = &t - &quotient * &new_t;
        let temp_r = &r - &quotient * &new_r;

        t = new_t;
        new_t = temp_t;

        r = new_r;
        new_r = temp_r;
    }

    if r != one {
        panic!("No modular inverse exists");
    }

    if t < zero {
        t += m.to_bigint().unwrap();
    }

    t.to_biguint().unwrap()
}