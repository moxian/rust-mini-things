use ::Data;

pub(crate) trait Semigroup: ::std::marker::Sized + Data + Clone {
    fn plus_equals(&mut self, rhs: &Self) {
        loop { }
    }

    fn is_zero(&self) -> bool {
        loop { }
    }
}

pub(crate) trait Monoid: Semigroup { }

pub(crate) trait Abelian: Monoid { }

impl Semigroup for isize { }
