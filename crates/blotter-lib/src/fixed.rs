use std::fmt::{Debug, Display, Formatter};
use std::num::ParseIntError;
use std::ops::{Add, Div, Mul, Neg, Sub};
use std::str::FromStr;

// 1 in fixed int terms means 0.001 (or 1 mm)

#[derive(Clone, Copy, Default)]
pub struct Fixed(pub i32);

impl Add<Fixed> for Fixed {
    type Output = Fixed;
    fn add(self, rhs: Fixed) -> Self::Output {
        Fixed(self.0 + rhs.0)
    }
}
// I think we can assume that a double holds the precision of a fixed point number
impl Add<f64> for Fixed {
    type Output = Fixed;
    fn add(self, rhs: f64) -> Self::Output {
        let cur: f64 = self.into();
        (cur + rhs).into()
    }
}

impl Sub<Fixed> for Fixed {
    type Output = Fixed;
    fn sub(self, rhs: Fixed) -> Self::Output {
        Fixed(self.0 - rhs.0)
    }
}

impl Sub<f64> for Fixed {
    type Output = Fixed;
    fn sub(self, rhs: f64) -> Self::Output {
        let cur: f64 = self.into();
        (cur - rhs).into()
    }
}

impl Mul<Fixed> for Fixed {
    type Output = Fixed;
    fn mul(self, rhs: Fixed) -> Self::Output {
        Fixed((((self.0 as i64) * (rhs.0 as i64)) / 1000) as i32)
    }
}

impl Mul<f64> for Fixed {
    type Output = Fixed;
    fn mul(self, rhs: f64) -> Self::Output {
        let cur: f64 = self.into();
        (cur * rhs).into()
    }
}

impl Div<Fixed> for Fixed {
    type Output = Fixed;
    fn div(self, rhs: Fixed) -> Self::Output {
        Fixed(((self.0 as i64 * 1000) / (rhs.0 as i64)) as i32)
    }
}

impl Div<f64> for Fixed {
    type Output = Fixed;
    fn div(self, rhs: f64) -> Self::Output {
        let cur: f64 = self.into();
        (cur / rhs).into()
    }
}

impl Neg for Fixed {
    type Output = Fixed;
    fn neg(self) -> Self::Output {
        Fixed(-self.0)
    }
}

impl From<i32> for Fixed {
    fn from(int: i32) -> Self {
        Fixed(int * 1000)
    }
}

impl From<Fixed> for i32 {
    fn from(fixed: Fixed) -> i32 {
        fixed.0 / 1000
    }
}

impl From<f32> for Fixed {
    fn from(float: f32) -> Self {
        Fixed((float * 1000.0) as i32)
    }
}

impl From<Fixed> for f32 {
    fn from(fixed: Fixed) -> f32 {
        fixed.0 as f32 / 1000.0
    }
}

impl From<f64> for Fixed {
    fn from(float: f64) -> Self {
        Fixed((float * 1000.0) as i32)
    }
}

impl From<Fixed> for f64 {
    fn from(fixed: Fixed) -> f64 {
        fixed.0 as f64 / 1000.0
    }
}


#[derive(Debug, Clone, Copy)]
pub enum FixedError {
    Overflow,
    Underflow,
    TooPrecise,
    NotAFixed
}

#[derive(Debug, Clone, Copy)]
enum FixedFromStrState
{
    CheckingSign, Integral, Fractional
}

impl FromStr for Fixed {
    type Err = FixedError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut sign = false;
        let mut integer: i32 = 0;
        let mut fraction = 0;
        let mut fraction_exp = 100;
        let mut state = FixedFromStrState::CheckingSign;
        for c in s.chars() {
            state = match state {
                FixedFromStrState::CheckingSign => {
                    if c == '-' {
                        sign = true;
                        FixedFromStrState::Integral
                    }
                    else if c == '+' {
                        FixedFromStrState::Integral
                    }
                    else if c == '.' {
                        FixedFromStrState::Fractional
                    }
                    else if c == '_' {
                        FixedFromStrState::Integral
                    }
                    else if let Some(d) = c.to_digit(10) {
                        integer = d as i32;
                        FixedFromStrState::Integral
                    }
                    else {
                        return Err(FixedError::NotAFixed);
                    }
                }
                FixedFromStrState::Integral => {
                    if let Some(d) = c.to_digit(10) {
                        integer *= 10;
                        integer += d as i32;
                        if (sign && (-integer) < (i32::MIN / 1000)) {
                            return Err(FixedError::Underflow);
                        }
                        else if (integer > (i32::MAX / 1000)) {
                            return Err(FixedError::Overflow);
                        }
                        FixedFromStrState::Integral
                    }
                    else if c == '.' {
                        FixedFromStrState::Fractional
                    }
                    else if c == '_' {
                        FixedFromStrState::Integral
                    }
                    else {
                        return Err(FixedError::NotAFixed);
                    }
                }
                FixedFromStrState::Fractional => {
                    if let Some(d) = c.to_digit(10) {
                        if fraction_exp == 0 {
                            return Err(FixedError::TooPrecise);
                        }
                        fraction += d as i32 * fraction_exp;
                        fraction_exp /= 10;
                    }
                    else if c != '_' {
                        return Err(FixedError::NotAFixed);
                    }
                    FixedFromStrState::Fractional
                }
            }
        }
        if sign {
            Ok(Fixed((-integer * 1000) - fraction))
        } else {
            Ok(Fixed((integer * 1000) + fraction))
        }
    }
}

impl Display for Fixed {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let integral = self.0 / 1000;
        let fractional = (self.0 % 1000).abs();
        write!(f, "{}.{:03}", integral, fractional)
    }
}

impl Debug for Fixed {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let integral = self.0 / 1000;
        let fractional = (self.0 % 1000).abs();
        write!(f, "{}.{:03}", integral, fractional)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_fix_displays_correctly()
    {
        assert_eq!(Fixed::from(-42).to_string(), "-42.000");
        assert_eq!("-42.53".parse::<Fixed>().unwrap().to_string(), "-42.530");
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FixedVec3 {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed
}

impl FixedVec3 {
    pub fn new(x: impl Into<Fixed>, y: impl Into<Fixed>, z: impl Into<Fixed>) -> Self
    {
        FixedVec3 {
            x: x.into(),
            y: y.into(),
            z: z.into()
        }
    }

    pub fn square_magnitude(self) -> f64
    {
        let x: f64 = self.x.into();
        let y: f64 = self.y.into();
        let z: f64 = self.z.into();
        x * x + y * y + z * z
    }

    pub fn magnitude(self) -> Fixed
    {
        self.square_magnitude().sqrt().into()
    }
    
}

impl Add<FixedVec3> for FixedVec3 {
    type Output = FixedVec3;

    fn add(self, rhs: FixedVec3) -> Self::Output {
        FixedVec3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z
        }
    }
}

impl Sub<FixedVec3> for FixedVec3 {
    type Output = FixedVec3;
    fn sub(self, rhs: FixedVec3) -> Self::Output {
        FixedVec3 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z
        }
    }
}

impl Neg for FixedVec3 {
    type Output = FixedVec3;
    fn neg(self) -> Self::Output {
        FixedVec3 {
            x: -self.x,
            y: -self.y,
            z: -self.z
        }
    }
}

impl Mul<Fixed> for FixedVec3 {
    type Output = FixedVec3;
    fn mul(self, rhs: Fixed) -> Self::Output {
        FixedVec3 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs
        }
    }
}

impl Mul<f64> for FixedVec3 {
    type Output = FixedVec3;
    fn mul(self, rhs: f64) -> Self::Output {
        FixedVec3 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs
        }
    }
}

impl Div<Fixed> for FixedVec3 {
    type Output = FixedVec3;
    fn div(self, rhs: Fixed) -> Self::Output {
        FixedVec3 {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs
        }
    }
}

impl Div<f64> for FixedVec3 {
    type Output = FixedVec3;
    fn div(self, rhs: f64) -> Self::Output {
        FixedVec3 {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs
        }
    }
}