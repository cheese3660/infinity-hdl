use crate::components::ComponentInterface;

pub struct StoreIter<'a, S: ?Sized> {
    store: &'a S,
    next: i32,
}

impl<'a, S: ComponentStore + ?Sized> Iterator for StoreIter<'a, S> {
    type Item = (i32, S::ItemRef<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        let count = self.store.count();
        while self.next < count {
            let id = self.next;
            self.next += 1;
            if let Some(item) = self.store.get(id) {
                return Some((id, item));
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.store.count().saturating_sub(self.next).max(0) as usize;
        (rem, Some(rem))
    }
}

pub trait ComponentStore: Default {
    type Item: ComponentInterface;
    type ItemRef<'a>: ComponentInterface where Self: 'a;
    type ItemRefMut<'a>: ComponentInterface where Self: 'a;

    fn get_mut(&self, idx: i32) -> Option<Self::ItemRefMut<'_>>;
    fn get(&self, idx: i32) -> Option<Self::ItemRef<'_>>;

    fn insert(&mut self, item: Self::Item) -> i32;

    fn count(&self) -> i32;

    fn iter(&self) -> StoreIter<'_, Self> {
        StoreIter { store: self, next: 0 }
    }
}


#[macro_export]
macro_rules! component_store {
    {
        $($vis:vis struct $store_name:ident<$enum_name:ident> {
            stateless {
                $($z_var:ident($z_ty:ty)),* $(,)?
            }
            stateful {
                $($s_var:ident($s_ty:ty)),* $(,)?
            }
        })*

    } => {
        $(
            component_store!{ @single
                $vis struct $store_name<$enum_name> {
                    stateless {
                        $($z_var($z_ty),)*
                    }
                    stateful {
                        $($s_var($s_ty),)*
                    }
                }
            }
        )*
    };

    {
        @single $vis:vis struct $store_name:ident<$enum_name:ident> {
            stateless {
                $($z_var:ident($z_ty:ty)),* $(,)?
            }
            stateful {
                $($s_var:ident($s_ty:ty)),* $(,)?
            }
        }
    } => {
        ::paste::paste! {
            $vis enum $enum_name {
                $($z_var($z_ty),)*
                $($s_var($s_ty),)*
            }

            impl $crate::components::ComponentInterface for $enum_name {
                fn num_inputs(&self) -> u16 {
                    match self {
                        $(Self::$z_var(v) => $crate::components::ComponentInterface::num_inputs(v),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::num_inputs(v),)*
                    }
                }
                fn num_outputs(&self) -> u16 {
                    match self {
                        $(Self::$z_var(v) => $crate::components::ComponentInterface::num_outputs(v),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::num_outputs(v),)*
                    }
                }
                fn id(&self) -> &'static str {
                    match self {
                        $(Self::$z_var(v) => $crate::components::ComponentInterface::id(v),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::id(v),)*
                    }
                }
                fn custom_data(&self) -> ::smallvec::SmallVec<[u8;16]> {
                    match self {
                        $(Self::$z_var(v) => $crate::components::ComponentInterface::custom_data(v),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::custom_data(v),)*
                    }
                }
                fn initial_state(&self, input_state: ::smallbitvec::SmallBitVec) -> ::smallbitvec::SmallBitVec {
                    match self {
                        $(Self::$z_var(v) => $crate::components::ComponentInterface::initial_state(v,input_state),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::initial_state(v,input_state),)*
                    }
                }
                fn linked_inputs(&self) -> ::smallvec::SmallVec<[$crate::components::InputLink;1]> {
                    match self {
                        $(Self::$z_var(v) => $crate::components::ComponentInterface::linked_inputs(v),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::linked_inputs(v),)*
                    }
                }
                fn mod_info(&self) -> Option<(&'static str,$crate::data_types::Version)> {
                    match self {
                        $(Self::$z_var(v) =>$crate::components::ComponentInterface::mod_info(v),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::mod_info(v),)*
                    }
                }
            }

            $(
                impl ::core::convert::From<$z_ty> for $enum_name {
                    fn from(v: $z_ty) -> Self {
                        Self::$z_var(v)
                    }
                }
            )*
            $(
                impl ::core::convert::From<$s_ty> for $enum_name {
                    fn from(v: $s_ty) -> Self {
                        Self::$s_var(v)
                    }
                }
            )*

            enum [<$store_name Location>] {
                $($z_var,)*
                $($s_var(i32),)*
            }

            $vis enum [<$enum_name Ref>]<'a> {
                $($z_var,)*
                $($s_var(::std::cell::Ref<'a, $s_ty>),)*
            }

            impl<'a> $crate::components::ComponentInterface for [<$enum_name Ref>]<'a> {
                fn num_inputs(&self) -> u16 {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::num_inputs(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::num_inputs(&**v),)*
                    }
                }
                fn num_outputs(&self) -> u16 {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::num_outputs(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::num_outputs(&**v),)*
                    }
                }
                fn id(&self) -> &'static str {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::id(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::id(&**v),)*
                    }
                }
                fn custom_data(&self) -> ::smallvec::SmallVec<[u8;16]> {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::custom_data(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::custom_data(&**v),)*
                    }
                }
                fn initial_state(&self, input_state: ::smallbitvec::SmallBitVec) -> ::smallbitvec::SmallBitVec {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::initial_state(&<$z_ty as ::std::default::Default>::default(),input_state),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::initial_state(&**v,input_state),)*
                    }
                }
                fn linked_inputs(&self) -> ::smallvec::SmallVec<[$crate::components::InputLink;1]> {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::linked_inputs(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::linked_inputs(&**v),)*
                    }
                }
                fn mod_info(&self) -> Option<(&'static str,$crate::data_types::Version)> {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::mod_info(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::mod_info(&**v),)*
                    }
                }
            }

            $vis enum [<$enum_name RefMut>]<'a> {
                $($z_var,)*
                $($s_var(::std::cell::RefMut<'a, $s_ty>),)*
            }


            impl<'a> $crate::components::ComponentInterface for [<$enum_name RefMut>]<'a> {
                fn num_inputs(&self) -> u16 {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::num_inputs(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::num_inputs(&**v),)*
                    }
                }
                fn num_outputs(&self) -> u16 {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::num_outputs(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::num_outputs(&**v),)*
                    }
                }
                fn id(&self) -> &'static str {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::id(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::id(&**v),)*
                    }
                }
                fn custom_data(&self) -> ::smallvec::SmallVec<[u8;16]> {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::custom_data(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::custom_data(&**v),)*
                    }
                }
                fn initial_state(&self, input_state: ::smallbitvec::SmallBitVec) -> ::smallbitvec::SmallBitVec {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::initial_state(&<$z_ty as ::std::default::Default>::default(),input_state),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::initial_state(&**v,input_state),)*
                    }
                }
                fn linked_inputs(&self) -> ::smallvec::SmallVec<[$crate::components::InputLink;1]> {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::linked_inputs(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::linked_inputs(&**v),)*
                    }
                }
                fn mod_info(&self) -> Option<(&'static str,$crate::data_types::Version)> {
                    match self {
                        $(Self::$z_var => $crate::components::ComponentInterface::mod_info(&<$z_ty as ::std::default::Default>::default()),)*
                        $(Self::$s_var(v) => $crate::components::ComponentInterface::mod_info(&**v),)*
                    }
                }
            }

            #[derive(::core::default::Default)]
            $vis struct $store_name {
                $(
                    [<$s_var:snake>]: ::boxcar::Vec<::std::cell::RefCell<$s_ty>>,
                )*
                _locations: ::std::vec::Vec<[<$store_name Location>]>
            }

            impl $crate::components::store::ComponentStore for $store_name {
                type Item = $enum_name;
                type ItemRef<'a> = [<$enum_name Ref>]<'a> where Self: 'a;
                type ItemRefMut<'a> = [<$enum_name RefMut>]<'a> where Self: 'a;

                fn get_mut(&self, idx: i32) -> ::core::option::Option<Self::ItemRefMut<'_>>
                {
                    match *self._locations.get(idx as usize)? {
                        $([<$store_name Location>]::$z_var => Some([<$enum_name RefMut>]::$z_var),)*
                        $([<$store_name Location>]::$s_var(v) => Some([<$enum_name RefMut>]::$s_var(self.[<$s_var:snake>][v as usize].borrow_mut())),)*
                    }
                }

                fn get(&self, idx: i32) -> ::core::option::Option<Self::ItemRef<'_>>
                {
                    match *self._locations.get(idx as usize)? {
                        $([<$store_name Location>]::$z_var => Some([<$enum_name Ref>]::$z_var),)*
                        $([<$store_name Location>]::$s_var(v) => Some([<$enum_name Ref>]::$s_var(self.[<$s_var:snake>][v as usize].borrow())),)*
                    }
                }

                fn insert(&mut self, item: Self::Item) -> i32
                {
                    let result = self._locations.len();
                    match item {
                        $([<$enum_name>]::$z_var(_) => self._locations.push([<$store_name Location>]::$z_var),)*
                        $([<$enum_name>]::$s_var(v) => {
                            let idx = self.[<$s_var:snake>].count() as i32;
                            self.[<$s_var:snake>].push(::std::cell::RefCell::new(v));
                            self._locations.push([<$store_name Location>]::$s_var(idx));
                        })*,
                    }

                    // Panic if we ever have more than 2 billion entities, logic world can't handle this
                    i32::try_from(result).expect("Component address overflow")
                }

                fn count(&self) -> i32
                {
                    self._locations.len() as i32
                }
            }
        }
    };
}