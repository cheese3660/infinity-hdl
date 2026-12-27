use ihdl_common::{
    BitString,
    Coordinate,
    IhdlNumber,
    Synthetic,
    ast::{Attribute, BinaryOperation, Expression, Number, Primary, SynthType},
};
use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum IndexSpec {
    DirectIndex(Number),
    RangeIndex(Number, Number)
}

impl IndexSpec {
    pub fn rank(specs: &[Self]) -> Option<usize> {
        if matches!(specs.last(), Some(IndexSpec::RangeIndex(_, _))) {
            return None;
        }
        Some(
            specs
                .iter()
                .filter(|x| matches!(x, IndexSpec::DirectIndex(_)))
                .count()
        )
    }

    pub fn width(&self) -> IhdlNumber {
        match self {
            IndexSpec::DirectIndex(_) => 1,
            IndexSpec::RangeIndex(t, d) => (t.value - d.value).abs() + 1
        }
    }

    pub fn indices(specs: &[Self]) -> Vec<(IhdlNumber, Coordinate)> {
        let mut offset: IhdlNumber = 0;
        let mut stride: IhdlNumber = 1;
        let mut result = Vec::new();

        for spec in specs {
            match spec {
                IndexSpec::DirectIndex(i) => {
                    result.push((offset + i.value * stride, i.coordinate.clone()));
                    offset = 0;
                    stride = 1;
                }
                IndexSpec::RangeIndex(from, to) => {
                    offset += from.value * stride;
                    stride *= (to.value - from.value).signum();
                }
            }
        }
        result
    }
}

impl TryFrom<&Expression> for IndexSpec {
    type Error = ();
    fn try_from(index: &Expression) -> Result<Self, Self::Error> {
        match index {
            Expression::Primary(Primary::Number(n)) => Ok(IndexSpec::DirectIndex(n.clone())),
            Expression::Binary(bin) => match &bin.op {
                BinaryOperation::Range => match (&bin.left, &bin.right) {
                    (
                        Expression::Primary(Primary::Number(from)),
                        Expression::Primary(Primary::Number(downto))
                    ) => Ok(IndexSpec::RangeIndex(from.clone(), downto.clone())),
                    _ => Err(())
                },
                _ => Err(())
            },
            _ => Err(())
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct PortInformation {
    pub width: u16,
    pub backdrive_capable: bool
}

impl PortInformation {
    pub fn peg(width: u16) -> PortInformation {
        PortInformation {
            width,
            backdrive_capable: false
        }
    }

    pub fn blotter(width: u16) -> PortInformation {
        PortInformation {
            width,
            backdrive_capable: true
        }
    }
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum CompileTimeValue {
    None, // None/NoConnect
    Number(IhdlNumber),
    String(BitString),
    Range(IhdlNumber, IhdlNumber)
}

impl CompileTimeValue {
    pub fn expand(&self, location: &Coordinate) -> Expression {
        match self {
            CompileTimeValue::None => Primary::NoConnect(().at(location)).into(),
            CompileTimeValue::Number(n) => Primary::Number((*n).at(location)).into(),
            CompileTimeValue::String(b) => Primary::String(b.clone().at(location)).into(),
            CompileTimeValue::Range(a, b) => Expression::range(
                Primary::Number((*a).at(location)),
                Primary::Number((*b).at(location))
            )
            .at(location)
            .into()
        }
    }
}

impl TryFrom<&Expression> for CompileTimeValue {
    type Error = ();
    fn try_from(expr: &Expression) -> Result<Self, Self::Error> {
        match expr {
            Expression::Primary(Primary::Number(n)) => Ok(CompileTimeValue::Number(n.value)),
            Expression::Primary(Primary::String(s)) => {
                Ok(CompileTimeValue::String(s.value.clone()))
            }
            Expression::Primary(Primary::NoConnect(_)) => Ok(CompileTimeValue::None),
            Expression::Binary(b) => match &b.op {
                BinaryOperation::Range => {
                    if let (
                        Ok(CompileTimeValue::Number(left)),
                        Ok(CompileTimeValue::Number(right))
                    ) = (
                        CompileTimeValue::try_from(&b.left),
                        CompileTimeValue::try_from(&b.right)
                    ) {
                        Ok(CompileTimeValue::Range(left, right).into())
                    } else {
                        Err(())
                    }
                }
                _ => Err(())
            },
            _ => Err(())
        }
    }
}

pub fn ty_width(ty: &SynthType) -> u16 {
    match ty {
        SynthType::Base(_) => 1,
        SynthType::Vector(v) => {
            let range = CompileTimeValue::try_from(&v.bounds);
            match range {
                Ok(CompileTimeValue::Range(left, right)) => ((left - right).abs() + 1) as u16,
                _ => 1
            }
        }
        SynthType::Array(_) => unreachable!()
    }
}

pub fn parallel_match(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| attr.name.as_ref() == "parallel")
}

pub fn total_match(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| attr.name.as_ref() == "total")
}

pub fn references(expr: &Expression, name: &Rc<str>) -> bool {
    match expr {
        Expression::Primary(Primary::Identifier(n)) => &n.value == name,
        Expression::Primary(_) => false,
        Expression::Unary(u) => references(&u.expr, name),
        Expression::Binary(b) => references(&b.left, name) || references(&b.right, name),
        Expression::Ternary(t) => {
            references(&t.condition, name)
                || references(&t.on_true, name)
                || t.on_false
                    .as_ref()
                    .map(|x| references(x, name))
                    .unwrap_or(false)
        }
        Expression::Cast(c) => references(&c.orig, name)
    }
}
