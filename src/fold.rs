//! Works out calculations whose values are all known, with exactly the results that Scratch would give.

use crate::lower::{HookBlock, HookInput, Operator, Value};

/// A block with two inputs, or what it gives.
pub fn operator(op: Operator, left: Value, right: Value) -> Value {
    if let (Some(left), Some(right)) = (number(&left), number(&right)) {
        match op {
            // These two are how `true` and `false` are written.
            Operator::Equal => return literal_bool(left == right),
            Operator::Greater => return literal_bool(left > right),
            Operator::Less => return literal_bool(left < right),
            _ => {
                if let Some(result) = arithmetic(op, left, right) {
                    return Value::Computed(result);
                }
            }
        }
    }
    match (op, known_bool(&left), known_bool(&right)) {
        (Operator::And, Some(false), _) | (Operator::And, _, Some(false)) => return literal_bool(false),
        (Operator::Or, Some(true), _) | (Operator::Or, _, Some(true)) => return literal_bool(true),
        (Operator::And | Operator::Or, Some(_), _) if is_condition(&right) => return right,
        (Operator::And | Operator::Or, _, Some(_)) if is_condition(&left) => return left,
        _ => {}
    }
    Value::Operator(op, Box::new(left), Box::new(right))
}

pub fn not(value: Value) -> Value {
    if let Some(known) = known_bool(&value) {
        return literal_bool(!known);
    }
    match value {
        Value::Not(inner) => *inner,
        other => Value::Not(Box::new(other)),
    }
}

/// A block that gives a value, or the value. Leaves out functions that browsers may round differently, such as `sin`.
pub fn hook(hook: HookBlock) -> Value {
    let result = match (hook.opcode.as_str(), &hook.inputs[..]) {
        ("operator_round", [(_, HookInput::Value(_, value))]) => number(value).map(round),
        ("operator_mathop", [(_, HookInput::Field(Value::Text(name))), (_, HookInput::Value(_, value))]) => {
            number(value).and_then(|value| match name.as_str() {
                "abs" => Some(value.abs()),
                "floor" => Some(value.floor()),
                "ceiling" => Some(value.ceil()),
                "sqrt" => Some(value.sqrt()),
                _ => None,
            })
        }
        _ => None,
    };
    result.and_then(storable).map_or(Value::Hook(hook), Value::Computed)
}

/// Scratch has no block for `true` or `false`, and a variable set to the word would hold text instead.
pub fn literal_bool(value: bool) -> Value {
    let right = Value::Number(if value { 1.0 } else { 0.0 });
    Value::Operator(Operator::Equal, Box::new(Value::Number(1.0)), Box::new(right))
}

/// Whether a condition always holds or never does.
pub fn known_bool(value: &Value) -> Option<bool> {
    let Value::Operator(Operator::Equal, left, right) = value else { return None };
    Some(number(left)? == number(right)?)
}

pub fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) | Value::Computed(number) => Some(*number),
        _ => None,
    }
}

/// Makes sure that Scratch has a number and not a text. A variable that was set to a written-out number holds text.
pub fn as_number(value: Value) -> Value {
    let is_number = match &value {
        Value::Number(number) => return Value::Computed(*number),
        Value::Computed(_) | Value::Length(_) | Value::Position(..) => true,
        Value::Operator(op, ..) => matches!(
            op,
            Operator::Add | Operator::Subtract | Operator::Multiply | Operator::Divide | Operator::Modulo
        ),
        Value::Hook(hook) => matches!(
            hook.opcode.as_str(),
            "operator_length" | "operator_mathop" | "operator_random" | "operator_round"
        ),
        _ => false,
    };
    if is_number { value } else { operator(Operator::Add, Value::Number(0.0), value) }
}

pub fn arithmetic(op: Operator, left: f64, right: f64) -> Option<f64> {
    storable(exact(op, left, right)?)
}

/// The same, if it does not matter whether 0 is negative.
pub fn known(op: Operator, left: f64, right: f64) -> Option<f64> {
    // Adding 0 changes nothing else.
    storable(exact(op, left, right)? + 0.0)
}

/// As JavaScript works it out, which can be infinity or "not a number".
pub fn exact(op: Operator, left: f64, right: f64) -> Option<f64> {
    Some(match op {
        Operator::Add => left + right,
        Operator::Subtract => left - right,
        Operator::Multiply => left * right,
        Operator::Divide => left / right,
        Operator::Modulo => {
            let rest = left % right;
            // The result has the sign of the right side.
            if rest / right < 0.0 { rest + right } else { rest }
        }
        _ => return None,
    })
}

/// Halves go up, also below zero.
pub fn round(value: f64) -> f64 {
    let below = value.floor();
    let rounded = if value - below >= 0.5 { below + 1.0 } else { below };
    // Scratch gives negative zero for these.
    if rounded == 0.0 && value < 0.0 { -0.0 } else { rounded }
}

/// A project cannot hold infinity or "not a number", and negative zero might not survive the editor.
fn storable(value: f64) -> Option<f64> {
    (value.is_finite() && !(value == 0.0 && value.is_sign_negative())).then_some(value)
}

/// Whether this always gives `true` or `false`. A variable could hold something else, if a list had no such item.
fn is_condition(value: &Value) -> bool {
    matches!(
        value,
        Value::Not(_)
            | Value::Contains(..)
            | Value::Operator(
                Operator::And | Operator::Or | Operator::Equal | Operator::Greater | Operator::Less,
                ..
            )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(op: Operator, left: f64, right: f64) -> Option<f64> {
        number(&operator(op, Value::Number(left), Value::Number(right)))
    }

    #[test]
    fn arithmetic_is_like_in_scratch() {
        assert_eq!(found(Operator::Add, 0.1, 0.2), Some(0.30000000000000004));
        assert_eq!(found(Operator::Multiply, 60.0, 60.0), Some(3600.0));
        assert_eq!(found(Operator::Modulo, -9.0, 5.0), Some(1.0));
        assert_eq!(found(Operator::Modulo, 9.0, -5.0), Some(-1.0));
        assert_eq!(found(Operator::Modulo, 5.5, 2.0), Some(1.5));
    }

    #[test]
    fn unusual_results_are_left_to_scratch() {
        assert_eq!(found(Operator::Divide, 1.0, 0.0), None);
        assert_eq!(found(Operator::Divide, 0.0, 0.0), None);
        assert_eq!(found(Operator::Modulo, 1.0, 0.0), None);
        assert_eq!(found(Operator::Multiply, 1e300, 1e300), None);
        assert_eq!(found(Operator::Multiply, 0.0, -1.0), None);
        assert_eq!(found(Operator::Modulo, -4.0, 2.0), None);
    }

    #[test]
    fn halves_go_up() {
        for (value, expected) in [
            (2.5, 3.0),
            (-2.5, -2.0),
            (-2.6, -3.0),
            (0.49999999999999994, 0.0),
            (4503599627370497.0, 4503599627370497.0),
        ] {
            assert_eq!(round(value), expected, "{value}");
        }
        assert!(round(-0.2).is_sign_negative());
    }
}
