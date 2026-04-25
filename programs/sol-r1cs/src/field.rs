use core::ops::{Add, Div, Mul, Sub};

const fn is_prime(n: u16) -> bool {
    if n < 2 {
        return false;
    }

    if n == 2 {
        return true;
    }

    if n % 2 == 0 {
        return false;
    }

    let mut divisor = 3u16;
    while (divisor as u32) * (divisor as u32) <= n as u32 {
        if n % divisor == 0 {
            return false;
        }
        divisor += 2;
    }

    true
}

const fn assert_prime_modulus(modulus: u16) {
    assert!(is_prime(modulus), "Mod Prime");
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PrimeField<const P: u16>(u16);

pub type F19 = PrimeField<19>;

impl<const P: u16> PrimeField<P> {
    pub const MODULUS: u16 = P;
    const ASSERT_PRIME: () = assert_prime_modulus(P);

    pub fn new(x: u16) -> Self {
        let () = Self::ASSERT_PRIME;
        Self(x % P)
    }

    pub fn zero() -> Self {
        let () = Self::ASSERT_PRIME;
        Self(0)
    }

    pub fn one() -> Self {
        let () = Self::ASSERT_PRIME;
        Self(1)
    }

    pub fn value(self) -> u16 {
        self.0
    }

    pub fn pow(self, mut exp: u16) -> Self {
        let () = Self::ASSERT_PRIME;

        let mut acc = Self::one();
        let mut base = self;

        while exp > 0 {
            if exp % 2 == 1 {
                acc = acc * base;
            }
            base = base * base;
            exp /= 2;
        }

        acc
    }

    pub fn inv(self) -> Self {
        let () = Self::ASSERT_PRIME;
        assert!(self.0 != 0, "Mulinv can't zero");
        self.pow(P - 2)
    }
}

impl<const P: u16> Add for PrimeField<P> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let () = Self::ASSERT_PRIME;
        PrimeField::new(((self.0 as u32 + rhs.0 as u32) % P as u32) as u16)
    }
}

impl<const P: u16> Sub for PrimeField<P> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        let () = Self::ASSERT_PRIME;
        if self.0 >= rhs.0 {
            PrimeField::new(self.0 - rhs.0)
        } else {
            PrimeField::new(P - (rhs.0 - self.0))
        }
    }
}

impl<const P: u16> Mul for PrimeField<P> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let () = Self::ASSERT_PRIME;
        PrimeField::new(((self.0 as u32 * rhs.0 as u32) % P as u32) as u16)
    }
}

impl<const P: u16> Div for PrimeField<P> {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        let () = Self::ASSERT_PRIME;
        self * rhs.inv()
    }
}

#[cfg(test)]
mod tests {
    use crate::field::is_prime;

    use super::{PrimeField, F19};

    #[test]
    fn is_prime_tests() {
        assert_eq!(is_prime(0), false);
        assert_eq!(is_prime(1), false);
        assert_eq!(is_prime(2), true);
        assert_eq!(is_prime(3), true);
        assert_eq!(is_prime(4), false);
        assert_eq!(is_prime(5), true);
        assert_eq!(is_prime(8), false);
    }

    #[test]
    fn prime_field_tests() {
        type F23 = PrimeField<23>;

        assert_eq!(F23::MODULUS, 23);
        assert_eq!(F23::zero().value(), 0);
        assert_eq!(F23::one().value(), 1);
        assert_eq!(F23::new(24).value(), 1);
        assert_eq!(F23::new(50).value(), 4);
    }

    #[test]
    fn prime_field_pow() {
        type F23 = PrimeField<23>;

        assert_eq!(F23::new(5).pow(1).0, 5);
        assert_eq!(F23::new(5).pow(2).0, 2);
        assert_eq!(F23::new(5).pow(5).0, 20);
    }

    #[test]
    fn prime_field_inv() {
        type F23 = PrimeField<23>;

        assert_eq!(F23::new(2).inv().0, 12);
        assert_eq!(F23::new(5).inv().0, 14);
        assert_eq!(F23::new(7).inv().0, 10);
    }

    #[test]
    fn prime_field_add() {
        type F32 = PrimeField<23>;

        assert_eq!((F32::new(5) + F32::new(18)).0, 0);
        assert_eq!((F32::new(1) + F32::new(11)).0, 12);
        assert_eq!((F32::new(22) + F32::new(22)).0, 21)
    }

    #[test]
    fn prime_field_sub() {
        type F32 = PrimeField<23>;

        assert_eq!((F32::new(5) - F32::new(18)).0, 10);
        assert_eq!((F32::new(1) - F32::new(11)).0, 13);
        assert_eq!((F32::new(22) - F32::new(22)).0, 0)
    }

    #[test]
    fn prime_field_mul() {
        type F32 = PrimeField<23>;

        assert_eq!((F32::new(5) * F32::new(18)).0, 21);
        assert_eq!((F32::new(1) * F32::new(11)).0, 11);
        assert_eq!((F32::new(22) * F32::new(22)).0, 1)
    }

    #[test]
    fn prime_field_div() {
        type F32 = PrimeField<23>;

        assert_eq!((F32::new(5) / F32::new(18)).0, 22);
        assert_eq!((F32::new(1) / F32::new(11)).0, 21);
        assert_eq!((F32::new(22) / F32::new(22)).0, 1)
    }
}
