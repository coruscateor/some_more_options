use std::{fmt::{Debug, Display}, mem, hash::Hash};

pub enum SettingValue<T>
{

    Value(T),
    Default

}

impl<T> SettingValue<T>
{

    pub fn is_value(&self) -> bool
    {

        matches!(self, Self::Value(_))

    }

    pub fn is_default(&self) -> bool
    {

        matches!(self, Self::Default)

    }

    pub fn as_ref(&self) -> Option<&T>
    {

        if let Self::Value(val) = self
        {
            
            Some(val)

        }
        else
        {

            None
            
        }

    }

    pub fn as_mut(&mut self) -> Option<&mut T>
    {

        if let Self::Value(val) = self
        {
            
            Some(val)

        }
        else
        {

            None
            
        }

    }

    pub fn as_ref_init(&mut self) -> &T
        where T: Default
    {

        if let Self::Value(val) = self
        {
            
            val

        }
        else
        {

            self.replace(T::default());

            self.as_ref().expect("Error: Value expected")
            
        }

    }

    pub fn as_mut_init(&mut self) -> &mut T
        where T: Default
    {

        if let Self::Value(val) = self
        {
            
            val

        }
        else
        {

            self.replace(T::default());

            self.as_mut().expect("Error: Value expected")
            
        }

    }

    pub fn default_value() -> T
        where T: Default
    {

        T::default()
        
    }

    pub fn default_or_value(&self) -> T
        where T: Default + Clone
    {

        match self
        {

            Self::Value(val) => val.clone(),
            Self::Default => T::default()

        }

    }

    pub const fn take(&mut self) -> Self
    {

        mem::replace(self, Self::Default)

    }

    pub fn replace(&mut self, value: T) -> Self
    {

        mem::replace(self, Self::Value(value))

    }

    pub fn value_or<F>(&self, func: F) -> T
        where F: FnOnce() -> T, T: Clone
    {

        match self
        {

            Self::Value(val) => val.clone(),
            Self::Default => func()

        }

    }
    
}

//Trait Implementations

impl<T> Clone for SettingValue<T>
    where T: Clone
{

    fn clone(&self) -> Self {
        match self {
            Self::Value(arg0) => Self::Value(arg0.clone()),
            Self::Default => Self::Default,
        }
    }

}

impl<T> Debug for SettingValue<T>
    where T: Debug
{

    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Value(arg0) => f.debug_tuple("Value").field(arg0).finish(),
            Self::Default => write!(f, "Default"),
        }
    }

}

impl<T> Default for SettingValue<T>
{

    fn default() -> Self
    {

        Self::Default
        
    }

}

impl<T> Hash for SettingValue<T>
    where T: Hash
{

    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
    }

}

impl<T> PartialEq for SettingValue<T>
    where T: PartialEq
{

    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Value(l0), Self::Value(r0)) => l0 == r0,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }

}

impl<T> Copy for SettingValue<T>
    where T: Copy
{
}

impl<T> Eq for SettingValue<T>
    where T: Eq
{
}

impl<T> Display for SettingValue<T>
    where T: Display
{

    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {

        match self
        {

            Self::Value(val) =>
            {

                write!(f, "{{ Value: {val} }}")

            },
            Self::Default =>
            {

                write!(f, "{{ Default }}")

            }

        }     
        
    }

}


