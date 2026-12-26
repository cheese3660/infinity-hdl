pub mod parsed;

pub const INDEX_PRECEDENCE: u16 = 90;
pub const MULTIPLY_PRECEDENCE: u16 = 75;
pub const DIVIDE_PRECEDENCE: u16 = 75;
pub const MODULO_PRECEDENCE: u16 = 75;
pub const CONCATENATE_PRECEDENCE: u16 = 65;
pub const ADD_PRECEDENCE: u16 = 70;
pub const SUBTRACT_PRECEDENCE: u16 = 70;
pub const AND_PRECEDENCE: u16 = 40;
pub const XOR_PRECEDENCE: u16 = 30;
pub const OR_PRECEDENCE: u16 = 28;
pub const EQUATE_PRECEDENCE: u16 = 25;
pub const NOT_EQUATE_PRECEDENCE: u16 = 25;
pub const ALIAS_PRECEDENCE: u16 = 20;
pub const RANGE_PRECEDENCE: u16 = 15;
