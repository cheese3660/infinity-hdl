use bumpalo::Bump;
pub use ihdl_macros::CloneIn;

pub trait CloneIn {
    type Cloned<'a>: Copy + 'a;
    fn clone_in(self, alloc: &Bump) -> Self::Cloned<'_>;
}

impl<T: CloneIn + Copy> CloneIn for &T {
    type Cloned<'a> = &'a T::Cloned<'a>;
    fn clone_in(self, alloc: &Bump) -> Self::Cloned<'_> {
        alloc.alloc((*self).clone_in(alloc))
    }
}

impl<T: CloneIn + Copy> CloneIn for &[T] {
    type Cloned<'a> = &'a [T::Cloned<'a>];
    fn clone_in(self, alloc: &Bump) -> Self::Cloned<'_> {
        alloc.alloc_slice_fill_iter(self.iter().map(|&x| x.clone_in(alloc)))
    }
}

impl<T: CloneIn + Copy> CloneIn for Option<T> {
    type Cloned<'a> = Option<T::Cloned<'a>>;
    fn clone_in(self, alloc: &Bump) -> Self::Cloned<'_> {
        self.map(|x| x.clone_in(alloc))
    }
}

macro_rules! impl_clone_tuple {
    ($($t:ident),*) => {
        #[allow(non_snake_case, reason="Generic macro")]
        impl<$($t: CloneIn + Copy),*> CloneIn for ($($t,)*) {
            type Cloned<'a> = ($($t::Cloned<'a>,)*);
            fn clone_in(self, alloc: &Bump) -> Self::Cloned<'_> {
                let ($($t,)*) = self;
                ($($t.clone_in(alloc),)*)
            }
        }
    };
}

impl_clone_tuple!(T1, T2);
