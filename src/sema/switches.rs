//! `switch`, as a statement and as a value.

use super::{
    Checker, Expr, Operand, Source, Stmt, StructValue, Ty, Warning, after, are_same, evaluate, is_raw_block,
    known, single_values, store_in, variables,
};
use crate::diagnostics::{Result, Span, fail};
use crate::syntax::ast::{self, BinaryOp};

/// What a `switch` compares, once it is checked.
struct Cases {
    /// The variables that the value has to be in, if it is worked out only once that way.
    held: Option<(Vec<super::VarId>, Operand)>,
    /// When each `case` runs.
    conditions: Vec<Expr>,
    /// If the value is one of an enum, the ones that have no `case`.
    missing: Option<Vec<String>>,
}

impl Checker<'_> {
    /// The conditions for the values of each `case`. `hold` creates variables for the value.
    fn cases(
        &mut self,
        value: &ast::Expr,
        cases: &[&[ast::Expr]],
        hold: impl FnOnce(&mut Self, Ty) -> Vec<super::VarId>,
    ) -> Result<Cases> {
        self.check_not_enum(value)?;
        if self.looks_like_list(value) {
            return fail(value.span, "a list cannot be compared, so `switch` cannot take one");
        }
        let (mut operand, ty) = self.value(value)?;
        let mut checked = Vec::new();
        let mut known: Vec<Vec<Expr>> = Vec::new();
        let mut are_known = true;
        for case in cases {
            let mut values = Vec::new();
            for case in *case {
                let (value, ty) = self.value(case)?;
                match evaluate(&value) {
                    Some(value) => {
                        let single = single_values(value);
                        if known.iter().any(|other| are_same(other, &single)) {
                            return fail(case.span, "there is a `case` for this already");
                        }
                        known.push(single);
                    }
                    None => are_known = false,
                }
                values.push((case, value, ty));
            }
            checked.push(values);
        }
        let is_simple = matches!(
            operand,
            Operand::One(Expr::Variable(_) | Expr::Param(_))
                | Operand::Struct(StructValue::Variables(_) | StructValue::Params(_))
        );
        let mut held = None;
        if let Some(value) = evaluate(&operand).filter(|_| are_known) {
            operand = value;
        } else if !(is_simple && are_known) && !self.has_lists(ty) {
            // It is only worked out once.
            let ids = hold(self, ty);
            held = Some((ids.clone(), std::mem::replace(&mut operand, variables(&ids, ty))));
        }
        let mut conditions = Vec::new();
        for values in checked {
            let mut condition = None;
            for (written, case, case_ty) in values {
                let left = (operand.clone(), ty);
                let same = self.same(BinaryOp::Equal, (value, left), (written, (case, case_ty)))?;
                condition = Some(match condition {
                    None => same,
                    Some(other) => Expr::Binary(BinaryOp::Or, Box::new(other), Box::new(same)),
                });
            }
            conditions.push(condition.expect("the parser wants a value"));
        }
        let missing = match ty {
            Ty::Enum(index) if are_known => {
                let has_case = |value: &String| {
                    known.iter().any(|case| matches!(&case[..], [Expr::Text(text)] if text == value))
                };
                let name = &self.enums[index].name;
                let missing = self.enums[index].values.iter().filter(|value| !has_case(value));
                Some(missing.map(|value| format!("`{name}.{value}`")).collect())
            }
            _ => None,
        };
        Ok(Cases { held, conditions, missing })
    }

    /// A `switch`, as an `if` for each `case`.
    pub(super) fn switch(
        &mut self,
        value: &ast::Expr,
        cases: &[ast::Case],
        otherwise: Option<&[ast::Stmt]>,
        out: &mut Vec<Stmt>,
    ) -> Result<()> {
        let value = &*self.moved(value);
        let written: Vec<Vec<ast::Expr>> = cases
            .iter()
            .map(|case| case.values.iter().map(|value| self.moved(value).into_owned()).collect())
            .collect();
        let written: Vec<&[ast::Expr]> = written.iter().map(Vec::as_slice).collect();
        let Cases { held, conditions, missing } = self.cases(value, &written, |checker, ty| {
            checker.declare("switch value", ty, false, checker.scope())
        })?;
        if let Some((ids, value)) = held {
            out.append(&mut self.before);
            out.push(Stmt::Set(ids, value, None));
        }
        let mut branches = Vec::new();
        for (condition, case) in conditions.into_iter().zip(cases) {
            branches.push((condition, self.block(&case.body)?));
        }
        let mut rest = self.block(otherwise.unwrap_or_default())?;
        if let Some(missing) = missing.filter(|_| otherwise.is_none_or(<[ast::Stmt]>::is_empty)) {
            // If there is a `case` for each value of an enum, it has to be one of them.
            if missing.is_empty() {
                (_, rest) = branches.pop().expect("there is one for each value");
            } else if otherwise.is_none() {
                let message = format!(
                    "this `switch` has no `case` for {}; add what is missing, or `else {{ }}` if nothing should \
                     happen then",
                    missing.join(" and ")
                );
                self.warnings.push(Warning { message, span: value.span, from_stage: self.from_stage });
            }
        }
        for (condition, body) in branches.into_iter().rev() {
            rest = vec![Stmt::If(condition, body, rest)];
        }
        out.append(&mut rest);
        Ok(())
    }

    /// A `switch` with a value in each `{ }`, as a `? :` for each `case`.
    pub(super) fn switch_value(
        &mut self,
        value: &ast::Expr,
        cases: &[ast::Choice],
        otherwise: Option<&ast::Expr>,
        span: Span,
    ) -> Result<(Operand, Ty)> {
        const NO_LISTS: &str = "a `switch` cannot give a list, or anything with a list in it; put statements in its \
                                `{ }` instead";
        let written: Vec<&[ast::Expr]> = cases.iter().map(|case| case.values.as_slice()).collect();
        let (before, Cases { held, conditions, missing }) = self
            .capture(|checker| checker.cases(value, &written, |checker, ty| checker.temporary(ty, false)))?;
        let mut before = before;
        before.extend(held.map(|(ids, value)| store_in(&ids, vec![(0..ids.len(), Source::Value(value))])));
        let mut expected = None;
        let mut values = Vec::new();
        for case in cases.iter().map(|case| &case.value).chain(otherwise) {
            self.check_not_enum(case)?;
            if self.looks_like_list(case) {
                return fail(case.span, NO_LISTS);
            }
            let mut ty = value_type();
            let checked = self.apart_value(|checker| {
                let (checked, found) = checker.value(case)?;
                ty = found;
                Ok(checked)
            })?;
            if self.has_lists(ty) {
                return fail(case.span, NO_LISTS);
            }
            if !is_raw_block(case) && ty != *expected.get_or_insert(ty) {
                let (first, found) = (self.type_name(expected.expect("it was set")), self.type_name(ty));
                let message = format!(
                    "all values of a `switch` need the same type, and this is a {found}, but the first one is a {first}"
                );
                return fail(case.span, message);
            }
            values.push(checked);
        }
        let mut rest = match (otherwise, missing) {
            (Some(_), _) => values.pop(),
            (None, Some(missing)) if missing.is_empty() => values.pop(),
            (None, Some(missing)) => {
                let message = format!(
                    "this `switch` gives a value, but has no `case` for {}; add what is missing, or `else {{ }}` with a \
                     value for everything else",
                    missing.join(" and ")
                );
                return fail(span, message);
            }
            (None, None) => {
                let message = "this `switch` gives a value, so it also needs `else { }` with the one for everything \
                               that has no `case`";
                return fail(span, message);
            }
        }
        .expect("there is at least one");
        // The last `case` for an enum needs no condition.
        for (condition, value) in conditions.into_iter().zip(values).rev() {
            rest = match known(&condition) {
                Some(Expr::Bool(true)) => value,
                Some(Expr::Bool(false)) => rest,
                _ => choice(condition, value, rest),
            };
        }
        Ok((after(before, rest), expected.unwrap_or_else(value_type)))
    }
}

/// The type of a raw block, which says nothing about what it gives.
fn value_type() -> Ty {
    Ty::One(super::Type::Num)
}

/// One of two values, which have the same type.
pub(super) fn choice(condition: Expr, yes: Operand, no: Operand) -> Operand {
    let condition = Box::new(condition);
    match (yes, no) {
        (Operand::Struct(yes), Operand::Struct(no)) => {
            Operand::Struct(StructValue::Choose(condition, Box::new(yes), Box::new(no)))
        }
        (yes, no) => Operand::One(Expr::Choose(condition, Box::new(yes.one()), Box::new(no.one()))),
    }
}
