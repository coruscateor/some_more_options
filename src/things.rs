use std::{fmt::{Debug, Display}, mem, hash::Hash};

pub enum Thing<T1, T2>
{

    Some1(T1),
    Some2(T2)

}

impl<T1, T2> Thing<T1, T2>
{

    pub const fn is_some1(&self) -> bool
    {

        matches!(self, Self::Some1(_))

    }

    pub const fn is_some2(&self) -> bool
    {

        matches!(self, Self::Some2(_))

    }

    pub const fn as_some1_ref(&self) -> Option<&T1>
    {

        if let Self::Some1(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some2_ref(&self) -> Option<&T2>
    {

        if let Self::Some2(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some1_mut(&mut self) -> Option<&mut T1>
    {

        if let Self::Some1(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some2_mut(&mut self) -> Option<&mut T2>
    {

        if let Self::Some2(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_ref(&self) -> Option<Thing<&T1, &T2>>
    {

        match self
        {

            Self::Some1(val) => Some(Thing::Some1(val)),
            Self::Some2(val) => Some(Thing::Some2(val))

        }

    }

    pub const fn as_mut(&mut self) -> Option<Thing<&mut T1, &mut T2>>
    {

        match self
        {

            Self::Some1(val) => Some(Thing::Some1(val)),
            Self::Some2(val) => Some(Thing::Some2(val))

        }

    }

    pub fn take(self) -> (Option<T1>, Option<T2>)
    {

        match self
        {

            Thing::Some1(val) =>  (Some(val), None),
            Thing::Some2(val) => (None, Some(val))

        }

    }

    pub fn take_some1(self) -> Option<T1>
    {

        match self
        {

            Thing::Some1(val) =>  Some(val),
            Thing::Some2(_) => None

        }

    }

    pub fn take_some2(self) -> Option<T2>
    {

        match self
        {

            Thing::Some1(_) =>  None,
            Thing::Some2(val) => Some(val)

        }

    }

    /*
    pub fn replace(&mut self, value: Thing<T1, T2>) -> Self
    {

        match value
        {

            Thing::Some1(val) => mem::replace(self, Self::Some1(val)),
            Thing::Some2(val) => mem::replace(self, Self::Some2(val))

        }

    }
    */

    pub const fn replace_some1(&mut self, value: T1) -> Self
    {

        mem::replace(self, Self::Some1(value))

    }

    pub const fn replace_some2(&mut self, value: T2) -> Self
    {

        mem::replace(self, Self::Some2(value))

    }

}

//Trait Implementations

impl<T1, T2> Clone for Thing<T1, T2>
    where T1: Clone, T2: Clone
{

    fn clone(&self) -> Self {
        match self {
            Self::Some1(arg0) => Self::Some1(arg0.clone()),
            Self::Some2(arg0) => Self::Some2(arg0.clone()),
        }
    }

}

impl<T1, T2> Debug for Thing<T1, T2>
    where T1: Debug, T2: Debug
{

    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {

        match self {
            Self::Some1(arg0) => f.debug_tuple("Some1").field(arg0).finish(),
            Self::Some2(arg0) => f.debug_tuple("Some2").field(arg0).finish(),
        }

    }

}

/*
impl<T1, T2> Default for Thing<T1, T2>
    where T1: Default //, T2: ?Default
{

    fn default() -> Self
    {

        Self::Some1(T1::default())
        
    }

}

impl<T1, T2> Default for Thing<T1, T2>
    where T2: Default //, T2: ?Default
{

    fn default() -> Self
    {

        Self::Some1(T2::default())
        
    }

}
*/

/*
impl<T1, T2> Default for Thing<T1, T2>
    where T1: Default, T2: Default
{

    fn default() -> Self
    {

        Self::None
        
    }

}
*/

impl<T1, T2> Hash for Thing<T1, T2>
    where T1: Hash, T2: Hash
{

    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
    }

}

impl<T1, T2> PartialEq for Thing<T1, T2>
    where T1: PartialEq, T2: PartialEq
{

    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Some1(l0), Self::Some1(r0)) => l0 == r0,
            (Self::Some2(l0), Self::Some2(r0)) => l0 == r0,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }

}

impl<T1, T2> Copy for Thing<T1, T2>
    where T1: Copy, T2: Copy
{
}

impl<T1, T2> Eq for Thing<T1, T2>
    where T1: Eq, T2: Eq
{
}



pub enum Thing2<T1, T2, T3>
{

    Some1(T1),
    Some2(T2),
    Some3(T3)

}

impl<T1, T2, T3> Thing2<T1, T2, T3>
{

    pub const fn is_some1(&self) -> bool
    {

        matches!(self, Self::Some1(_))

    }

    pub const fn is_some2(&self) -> bool
    {

        matches!(self, Self::Some2(_))

    }

    pub const fn is_some3(&self) -> bool
    {

        matches!(self, Self::Some3(_))

    }

    pub const fn as_some1_ref(&self) -> Option<&T1>
    {

        if let Self::Some1(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some2_ref(&self) -> Option<&T2>
    {

        if let Self::Some2(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some3_ref(&self) -> Option<&T3>
    {

        if let Self::Some3(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some1_mut(&mut self) -> Option<&mut T1>
    {

        if let Self::Some1(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some2_mut(&mut self) -> Option<&mut T2>
    {

        if let Self::Some2(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some3_mut(&mut self) -> Option<&mut T3>
    {

        if let Self::Some3(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_ref(&self) -> Option<Thing2<&T1, &T2, &T3>>
    {

        match self
        {

            Self::Some1(val) => Some(Thing2::Some1(val)),
            Self::Some2(val) => Some(Thing2::Some2(val)),
            Self::Some3(val) => Some(Thing2::Some3(val))

        }

    }

    pub const fn as_mut(&mut self) -> Option<Thing2<&mut T1, &mut T2, &mut T3>>
    {

        match self
        {

            Self::Some1(val) => Some(Thing2::Some1(val)),
            Self::Some2(val) => Some(Thing2::Some2(val)),
            Self::Some3(val) => Some(Thing2::Some3(val))

        }

    }

    pub fn take(self) -> (Option<T1>, Option<T2>, Option<T3>)
    {

        match self
        {

            Thing2::Some1(val) =>  (Some(val), None, None),
            Thing2::Some2(val) => (None, Some(val), None),
            Thing2::Some3(val) => (None, None, Some(val))

        }

    }

    pub fn take_some1(self) -> Option<T1>
    {

        match self
        {

            Thing2::Some1(val) =>  Some(val),
            Thing2::Some2(_) => None,
            Thing2::Some3(_) => None

        }

    }

    pub fn take_some2(self) -> Option<T2>
    {

        match self
        {

            Thing2::Some1(_) =>  None,
            Thing2::Some2(val) => Some(val),
            Thing2::Some3(_) => None

        }

    }

    pub fn take_some3(self) -> Option<T3>
    {

        match self
        {

            Thing2::Some1(_) =>  None,
            Thing2::Some2(_) => None,
            Thing2::Some3(val) => Some(val)

        }

    }

    /*
    pub fn replace(&mut self, value: Thing2<T1, T2, T3>) -> Self
    {

        match value
        {

            Thing2::Some1(val) => mem::replace(self, Self::Some1(val)),
            Thing2::Some2(val) => mem::replace(self, Self::Some2(val)),
            Thing2::Some3(val) => mem::replace(self, Self::Some3(val))

        }

    }
    */

    pub fn replace_thing(&mut self, value: Thing<T1, T2>) -> Self
    {

        match value
        {

            Thing::Some1(val) => mem::replace(self, Self::Some1(val)),
            Thing::Some2(val) => mem::replace(self, Self::Some2(val))

        }

    }

    pub const fn replace_some1(&mut self, value: T1) -> Self
    {

        mem::replace(self, Self::Some1(value))

    }

    pub const fn replace_some2(&mut self, value: T2) -> Self
    {

        mem::replace(self, Self::Some2(value))

    }

    pub const fn replace_some3(&mut self, value: T3) -> Self
    {

        mem::replace(self, Self::Some3(value))

    }

}

//Trait Implementations

impl<T1, T2, T3> Clone for Thing2<T1, T2, T3>
    where T1: Clone, T2: Clone, T3: Clone
{

    fn clone(&self) -> Self {
        match self {
            Self::Some1(arg0) => Self::Some1(arg0.clone()),
            Self::Some2(arg0) => Self::Some2(arg0.clone()),
            Self::Some3(arg0) => Self::Some3(arg0.clone()),
        }
    }

}

impl<T1, T2, T3> Debug for Thing2<T1, T2, T3>
    where T1: Debug, T2: Debug, T3: Debug
{

    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Some1(arg0) => f.debug_tuple("Some1").field(arg0).finish(),
            Self::Some2(arg0) => f.debug_tuple("Some2").field(arg0).finish(),
            Self::Some3(arg0) => f.debug_tuple("Some3").field(arg0).finish(),
        }
    }

}

/*
impl<T1, T2, T3> Default for Thing2<T1, T2, T3>
{

    fn default() -> Self
    {

        Self::None
        
    }

}
*/

impl<T1, T2, T3> Hash for Thing2<T1, T2, T3>
    where T1: Hash, T2: Hash, T3: Hash
{

    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
    }

}

impl<T1, T2, T3> PartialEq for Thing2<T1, T2, T3>
    where T1: PartialEq, T2: PartialEq, T3: PartialEq
{

    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Some1(l0), Self::Some1(r0)) => l0 == r0,
            (Self::Some2(l0), Self::Some2(r0)) => l0 == r0,
            (Self::Some3(l0), Self::Some3(r0)) => l0 == r0,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }

}

impl<T1, T2, T3> Copy for Thing2<T1, T2, T3>
    where T1: Copy, T2: Copy, T3: Copy
{
}

impl<T1, T2, T3> Eq for Thing2<T1, T2, T3>
    where T1: Eq, T2: Eq, T3: Eq
{
}



pub enum Thing3<T1, T2, T3, T4>
{

    Some1(T1),
    Some2(T2),
    Some3(T3),
    Some4(T4)

}

impl<T1, T2, T3, T4> Thing3<T1, T2, T3, T4>
{

    pub const fn is_some1(&self) -> bool
    {

        matches!(self, Self::Some1(_))

    }

    pub const fn is_some2(&self) -> bool
    {

        matches!(self, Self::Some2(_))

    }

    pub const fn is_some3(&self) -> bool
    {

        matches!(self, Self::Some3(_))

    }

    pub const fn is_some4(&self) -> bool
    {

        matches!(self, Self::Some3(_))

    }

    pub const fn as_some1_ref(&self) -> Option<&T1>
    {

        if let Self::Some1(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some2_ref(&self) -> Option<&T2>
    {

        if let Self::Some2(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some3_ref(&self) -> Option<&T3>
    {

        if let Self::Some3(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some4_ref(&self) -> Option<&T4>
    {

        if let Self::Some4(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some1_mut(&mut self) -> Option<&mut T1>
    {

        if let Self::Some1(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some2_mut(&mut self) -> Option<&mut T2>
    {

        if let Self::Some2(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some3_mut(&mut self) -> Option<&mut T3>
    {

        if let Self::Some3(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_some4_mut(&mut self) -> Option<&mut T4>
    {

        if let Self::Some4(val) = self
        {

            return Some(val);

        }

        None

    }

    pub const fn as_ref(&self) -> Option<Thing3<&T1, &T2, &T3, &T4>>
    {

        match self
        {

            Self::Some1(val) => Some(Thing3::Some1(val)),
            Self::Some2(val) => Some(Thing3::Some2(val)),
            Self::Some3(val) => Some(Thing3::Some3(val)),
            Self::Some4(val) => Some(Thing3::Some4(val))

        }

    }

    pub const fn as_mut(&mut self) -> Option<Thing3<&mut T1, &mut T2, &mut T3, &mut T4>>
    {

        match self
        {

            Self::Some1(val) => Some(Thing3::Some1(val)),
            Self::Some2(val) => Some(Thing3::Some2(val)),
            Self::Some3(val) => Some(Thing3::Some3(val)),
            Self::Some4(val) => Some(Thing3::Some4(val))
            
        }

    }

    pub fn take(self) -> (Option<T1>, Option<T2>, Option<T3>, Option<T4>)
    {

        match self
        {

            Thing3::Some1(val) =>  (Some(val), None, None, None),
            Thing3::Some2(val) => (None, Some(val), None, None),
            Thing3::Some3(val) => (None, None, Some(val), None),
            Thing3::Some4(val) => (None, None, None, Some(val))

        }

    }

    pub fn take_some1(self) -> Option<T1>
    {

        match self
        {

            Thing3::Some1(val) =>  Some(val),
            Thing3::Some2(_) => None,
            Thing3::Some3(_) => None,
            Thing3::Some4(_) => None

        }

    }

    pub fn take_some2(self) -> Option<T2>
    {

        match self
        {

            Thing3::Some1(_) =>  None,
            Thing3::Some2(val) => Some(val),
            Thing3::Some3(_) => None,
            Thing3::Some4(_) => None

        }

    }

    pub fn take_some3(self) -> Option<T3>
    {

        match self
        {

            Thing3::Some1(_) =>  None,
            Thing3::Some2(_) => None,
            Thing3::Some3(val) => Some(val),
            Thing3::Some4(_) => None

        }

    }

    pub fn take_some4(self) -> Option<T4>
    {

        match self
        {

            Thing3::Some1(_) =>  None,
            Thing3::Some2(_) => None,
            Thing3::Some3(_) => None,
            Thing3::Some4(val) => Some(val)

        }

    }

    /*
    pub fn replace(&mut self, value: Thing3<T1, T2, T3, T4>) -> Self
    {

        match value
        {

            Thing3::Some1(val) => mem::replace(self, Self::Some1(val)),
            Thing3::Some2(val) => mem::replace(self, Self::Some2(val)),
            Thing3::Some3(val) => mem::replace(self, Self::Some3(val)),
            Thing3::Some4(val) => mem::replace(self, Self::Some4(val))

        }

    }
    */
    
    pub fn replace_thing2(&mut self, value: Thing2<T1, T2, T3>) -> Self
    {

        match value
        {

            Thing2::Some1(val) => mem::replace(self, Self::Some1(val)),
            Thing2::Some2(val) => mem::replace(self, Self::Some2(val)),
            Thing2::Some3(val) => mem::replace(self, Self::Some3(val))

        }

    }

    pub fn replace_thing(&mut self, value: Thing<T1, T2>) -> Self
    {

        match value
        {

            Thing::Some1(val) => mem::replace(self, Self::Some1(val)),
            Thing::Some2(val) => mem::replace(self, Self::Some2(val))

        }

    }

    pub const fn replace_some1(&mut self, value: T1) -> Self
    {

        mem::replace(self, Self::Some1(value))

    }

    pub const fn replace_some2(&mut self, value: T2) -> Self
    {

        mem::replace(self, Self::Some2(value))

    }

    pub const fn replace_some3(&mut self, value: T3) -> Self
    {

        mem::replace(self, Self::Some3(value))

    }

    pub const fn replace_some4(&mut self, value: T4) -> Self
    {

        mem::replace(self, Self::Some4(value))

    }

}

//Trait Implementations

impl<T1, T2, T3, T4> Clone for Thing3<T1, T2, T3, T4>
    where T1: Clone, T2: Clone, T3: Clone, T4: Clone
{

    fn clone(&self) -> Self {
        match self {
            Self::Some1(arg0) => Self::Some1(arg0.clone()),
            Self::Some2(arg0) => Self::Some2(arg0.clone()),
            Self::Some3(arg0) => Self::Some3(arg0.clone()),
            Self::Some4(arg0) => Self::Some4(arg0.clone()),
        }
    }

}

impl<T1, T2, T3, T4> Debug for Thing3<T1, T2, T3, T4>
    where T1: Debug, T2: Debug, T3: Debug, T4: Debug
{

    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Some1(arg0) => f.debug_tuple("Some1").field(arg0).finish(),
            Self::Some2(arg0) => f.debug_tuple("Some2").field(arg0).finish(),
            Self::Some3(arg0) => f.debug_tuple("Some3").field(arg0).finish(),
            Self::Some4(arg0) => f.debug_tuple("Some4").field(arg0).finish(),
        }
    }

}

/*
impl<T1, T2, T3, T4> Default for Thing3<T1, T2, T3, T4>
{

    fn default() -> Self
    {

        Self::None
        
    }

}
*/

impl<T1, T2, T3, T4> Hash for Thing3<T1, T2, T3, T4>
    where T1: Hash, T2: Hash, T3: Hash, T4: Hash
{

    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
    }

}

impl<T1, T2, T3, T4> PartialEq for Thing3<T1, T2, T3, T4>
    where T1: PartialEq, T2: PartialEq, T3: PartialEq, T4: PartialEq
{

    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Some1(l0), Self::Some1(r0)) => l0 == r0,
            (Self::Some2(l0), Self::Some2(r0)) => l0 == r0,
            (Self::Some3(l0), Self::Some3(r0)) => l0 == r0,
            (Self::Some4(l0), Self::Some4(r0)) => l0 == r0,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }

}

impl<T1, T2, T3, T4> Copy for Thing3<T1, T2, T3, T4>
    where T1: Copy, T2: Copy, T3: Copy, T4: Copy
{
}

impl<T1, T2, T3, T4> Eq for Thing3<T1, T2, T3, T4>
    where T1: Eq, T2: Eq, T3: Eq, T4: Eq
{
}
