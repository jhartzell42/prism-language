//! Plain data at the World's edge: [`Pod`], paths, and the `^Pod` traits.
//!
//! Inside a program every value is typed Rust. A World sees none of them: elements,
//! answers, pushes and requests cross as plain data (Semantics ch. 9, "External Worlds
//! see plain data"), and a [`Pod`] is that data. A program turns its values into `Pod`s
//! through [`ToPod`] and back through [`FromPod`], derived per type by the templates; the
//! library implements both for its own types. A `Pod` prints in the transcript's spelling
//! ([`crate::print`]), reads back ([`crate::read`]), and is totally ordered, so pushes and
//! the ready state key by element value.

use std::fmt;
use std::rc::Rc;

use crate::collections::{Array, Map, Text};
use crate::float::Float;
use crate::num::{Int, Nat};

/// A plain value as a World sees it.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Pod {
    Unit,
    Bool(bool),
    /// `Nat`, `Int` and the sized integers alike: a test's literal `1` matches any.
    Int(Int),
    Float(Float),
    Char(char),
    Text(Text),
    /// Nanoseconds.
    Duration(i128),
    /// `Name(f=v, ..)`, fields in declaration order.
    Record(Rc<str>, Vec<(Rc<str>, Pod)>),
    /// `Ctor a, b`; a unit type's value (`click`) and a fault kind (`Fs.NotFound`) are
    /// choices with no arguments.
    Choice(ConstructorName, Vec<Pod>),
    /// `Fam.Tag(f=v, ..)`: an element's `Level`, or an `Edge`'s value.
    Element(Rc<str>, Vec<(Rc<str>, Pod)>),
    Tuple(Vec<Pod>),
    Array(Vec<Pod>),
    /// Entries in ascending key order.
    Map(Vec<(Pod, Pod)>),
    Nil,
    Some(Box<Pod>),
    /// `-`: a part of a sparse tuple that is not there (Type System ch. 2, "Bundles and
    /// sparse tuples"): an answer to a bundle of several events holds the parts that fired.
    Absent,
    /// `~ x`.
    Ok(Box<Pod>),
    /// A failed `~T`: its `Error` record.
    Failed(Box<Pod>),
    Path(Path),
    /// A value whose type has its own `impl ^Show`: it prints as the impl's text and
    /// matches as its structure (transcripts print by `^Show`, Type System ch. 2).
    Shown(ShownText, Box<Pod>),
}

/// A `Pod::Shown`'s text: what it prints as. It takes no part in equality, order or
/// hashing, which go by the structure (a chess `Spot` orders by its rank and file, not
/// by its name `e2`).
#[derive(Clone, Debug)]
pub struct ShownText(pub Rc<str>);

impl PartialEq for ShownText {
    fn eq(&self, _: &ShownText) -> bool {
        true
    }
}
impl Eq for ShownText {}
impl PartialOrd for ShownText {
    fn partial_cmp(&self, o: &ShownText) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for ShownText {
    fn cmp(&self, _: &ShownText) -> std::cmp::Ordering {
        std::cmp::Ordering::Equal
    }
}
impl std::hash::Hash for ShownText {
    fn hash<H: std::hash::Hasher>(&self, _: &mut H) {}
}
impl From<&str> for ShownText {
    fn from(s: &str) -> ShownText {
        ShownText(s.into())
    }
}

fn named(fields: Vec<(&str, Pod)>) -> Vec<(Rc<str>, Pod)> {
    fields.into_iter().map(|(n, v)| (n.into(), v)).collect()
}

impl Pod {
    pub fn text(s: impl Into<Text>) -> Pod {
        Pod::Text(s.into())
    }
    pub fn int(n: i64) -> Pod {
        Pod::Int(Int::from(n))
    }
    /// A choice with no arguments: `click`, `Read`, `Fs.NotFound`.
    pub fn name(ctor: &str) -> Pod {
        Pod::Choice(ctor.into(), Vec::new())
    }
    pub fn record(name: &str, fields: Vec<(&str, Pod)>) -> Pod {
        Pod::Record(name.into(), named(fields))
    }
    pub fn element(tag: &str, fields: Vec<(&str, Pod)>) -> Pod {
        Pod::Element(tag.into(), named(fields))
    }
    /// The value a `Shown` stands for; any other value is itself.
    pub fn structure(&self) -> &Pod {
        if let Pod::Shown(_, p) = self { p.structure() } else { self }
    }
    /// The value with every `Shown` in it replaced by what it stands for: the structure
    /// `^Pod`'s text form writes (`Print`, a `^Pod` type's `Encode`), which reads back as
    /// the value whatever its types' own `impl ^Debug` print.
    pub fn structural(&self) -> Pod {
        let fields = |fs: &Vec<(Rc<str>, Pod)>| fs.iter().map(|(n, v)| (n.clone(), v.structural())).collect();
        let items = |xs: &Vec<Pod>| xs.iter().map(Pod::structural).collect();
        match self {
            Pod::Shown(_, p) => p.structural(),
            Pod::Record(n, fs) => Pod::Record(n.clone(), fields(fs)),
            Pod::Element(n, fs) => Pod::Element(n.clone(), fields(fs)),
            Pod::Choice(c, xs) => Pod::Choice(c.clone(), items(xs)),
            Pod::Tuple(xs) => Pod::Tuple(items(xs)),
            Pod::Array(xs) => Pod::Array(items(xs)),
            Pod::Map(es) => Pod::Map(es.iter().map(|(k, v)| (k.structural(), v.structural())).collect()),
            Pod::Some(p) => Pod::Some(Box::new(p.structural())),
            Pod::Ok(p) => Pod::Ok(Box::new(p.structural())),
            Pod::Failed(p) => Pod::Failed(Box::new(p.structural())),
            other => other.clone(),
        }
    }
    /// A record's or element's field.
    pub fn field(&self, name: &str) -> Option<&Pod> {
        let (Pod::Record(_, fs) | Pod::Element(_, fs)) = self.structure() else { return None };
        fs.iter().find(|(n, _)| &**n == name).map(|(_, v)| v)
    }
    /// An element's qualified tag.
    pub fn tag(&self) -> Option<&str> {
        if let Pod::Element(t, _) = self.structure() { Some(t) } else { None }
    }
    pub fn as_text(&self) -> Option<&Text> {
        if let Pod::Text(t) = self.structure() { Some(t) } else { None }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self.structure() {
            Pod::Float(f) => Some(f.0),
            Pod::Int(n) => n.to_i64().map(|n| n as f64),
            _ => None,
        }
    }
    /// Every element inside this value, itself included: a check matches at any depth, by
    /// the GUI library's convention that a container holds its children in a field.
    pub fn elements<'a>(&'a self, out: &mut Vec<&'a Pod>) {
        match self.structure() {
            Pod::Element(_, fs) => {
                out.push(self);
                fs.iter().for_each(|(_, v)| v.elements(out))
            }
            Pod::Record(_, fs) => fs.iter().for_each(|(_, v)| v.elements(out)),
            Pod::Choice(_, xs) | Pod::Tuple(xs) | Pod::Array(xs) => xs.iter().for_each(|v| v.elements(out)),
            Pod::Map(es) => es.iter().for_each(|(_, v)| v.elements(out)),
            Pod::Some(x) | Pod::Ok(x) => x.elements(out),
            _ => {}
        }
    }
}

/// A choice's constructor as plain data holds it: its name, and its case's position in its
/// type when the value came from a typed value (a derived `to_pod` writes it). A type's
/// derived `^Ord` orders its cases as they are declared (`White` before `Black` in `choice:
/// White, Black`), and plain data of the type orders the same way: by position where both
/// sides know theirs, so a path's key, a document's lists and a printed map are in the
/// key type's own order. A constructor read from text (a test's pattern, a World's own
/// value) knows no position and orders by its name; no ordered collection holds both
/// (the Test World finds a place a script names by its printed path). Equality and the
/// hash go by the name alone.
#[derive(Clone, Debug)]
pub struct ConstructorName {
    name: Rc<str>,
    position: Option<u32>,
}

impl ConstructorName {
    /// The constructor `name`, the case at `position` in its type's declaration.
    pub fn at(name: &str, position: u32) -> ConstructorName {
        ConstructorName { name: name.into(), position: Some(position) }
    }
    pub fn name(&self) -> &Rc<str> {
        &self.name
    }
    pub fn position(&self) -> Option<u32> {
        self.position
    }
}

impl From<&str> for ConstructorName {
    fn from(name: &str) -> ConstructorName {
        ConstructorName { name: name.into(), position: None }
    }
}

impl From<String> for ConstructorName {
    fn from(name: String) -> ConstructorName {
        ConstructorName { name: name.into(), position: None }
    }
}

impl From<Rc<str>> for ConstructorName {
    fn from(name: Rc<str>) -> ConstructorName {
        ConstructorName { name, position: None }
    }
}

impl std::ops::Deref for ConstructorName {
    type Target = str;
    fn deref(&self) -> &str {
        &self.name
    }
}

impl PartialEq for ConstructorName {
    fn eq(&self, other: &ConstructorName) -> bool {
        self.name == other.name
    }
}

impl Eq for ConstructorName {}

impl std::hash::Hash for ConstructorName {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state)
    }
}

impl Ord for ConstructorName {
    fn cmp(&self, other: &ConstructorName) -> std::cmp::Ordering {
        if self.name == other.name {
            return std::cmp::Ordering::Equal;
        }
        match (self.position, other.position) {
            (Some(a), Some(b)) if a != b => a.cmp(&b),
            _ => self.name.cmp(&other.name),
        }
    }
}

impl PartialOrd for ConstructorName {
    fn partial_cmp(&self, other: &ConstructorName) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// One step of a path: an element statement's position, a `rebuild`'s generation `#g`,
/// a `for`'s or host document's key `[k]` (Semantics ch. 8), or the start of a widget
/// application's own list of positions (ruling PL: a path is a list of lists, one per
/// widget application; written `/` between widgets and `.` inside one).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Segment {
    Pos(u32),
    Gen(u32),
    Key(Pod),
    Call,
}

/// A place's path. The derived order is document order: a path before every path it
/// prefixes, and the book's order within one depth.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Debug)]
pub struct Path(pub Vec<Segment>);

impl Path {
    pub fn root() -> Path {
        Path(Vec::new())
    }
    pub fn child(&self, seg: Segment) -> Path {
        Path(self.0.iter().cloned().chain([seg]).collect())
    }
    /// The child at an element statement's position.
    pub fn at(&self, pos: u32) -> Path {
        self.child(Segment::Pos(pos))
    }
    /// The start of a widget application's own list (ruling PL): its places are counted
    /// from here, whatever its caller builds around it.
    pub fn call(&self) -> Path {
        self.child(Segment::Call)
    }
    /// The path `rest` under this one: a hosted child's place, relative to the child,
    /// under the child's root.
    pub fn join(&self, rest: &Path) -> Path {
        Path(self.0.iter().chain(rest.0.iter()).cloned().collect())
    }
    pub fn segments(&self) -> &[Segment] {
        &self.0
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&crate::print::path(self))
    }
}

/// A `Pod` placed in a text is the value it holds, as its own type places it (ruling DD:
/// a placeholder wants `^Display`): a text or a character as itself, anything else as it
/// prints. A placeholder over a type held as plain data (an associated type at a
/// variable, doc-sk-existential-seat-key's `SeatId d r`) meets a `Pod` here.
impl fmt::Display for Pod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Pod::Text(t) => fmt::Display::fmt(t, f),
            Pod::Char(c) => fmt::Display::fmt(c, f),
            other => f.write_str(&crate::print::show(other)),
        }
    }
}

/// A failure that escapes a tick, which then never happened (Semantics ch. 9, ch. 10).
/// A Prism `~` value is data instead: a `Result<T, Error>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub kind: String,
    pub message: String,
}

impl Fault {
    pub fn new(kind: &str, message: impl Into<String>) -> Fault {
        Fault { kind: kind.into(), message: message.into() }
    }
    /// A World answered no place, or with data of the wrong type.
    pub fn answer(message: impl Into<String>) -> Fault {
        Fault::new("Runtime.Answer", message)
    }
    /// A row of a recursive widget deeper than the compiler inlined it was built.
    pub fn too_deep(message: impl Into<String>) -> Fault {
        Fault::new("Runtime.TooDeep", message)
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)
    }
}

impl std::error::Error for Fault {}

/// Prism's `Error`, a `~T`'s failure: a fault kind and a message. The kind is a value
/// (ruling TF, "faults hold typed values"): its tag's name, `Fs.NotFound`, and the fields
/// it was made with, `Count.TooMany(limit=5, asked=6)`, as plain data in declaration
/// order; a kind that is its tag alone has none.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Error {
    pub kind_p: Rc<str>,
    pub kind_fields: Vec<(Rc<str>, Pod)>,
    pub message_p: Text,
}

impl Error {
    pub fn new(kind: &str, message: impl Into<Text>) -> Error {
        Error { kind_p: kind.into(), kind_fields: Vec::new(), message_p: message.into() }
    }

    /// An error of a kind given as a value: a choice with no arguments (a kind that is
    /// its tag alone), or a tag's value with its fields. `None` for any other data.
    pub fn of_kind(kind: &Pod, message: impl Into<Text>) -> Option<Error> {
        match kind.structure() {
            Pod::Choice(name, a) if a.is_empty() => Some(Error::new(name.name(), message)),
            Pod::Element(name, fields) => Some(Error { kind_p: name.clone(), kind_fields: fields.clone(), message_p: message.into() }),
            _ => None,
        }
    }

    /// The kind as a value: what `e.kind` reads, and what a World and a transcript see.
    pub fn kind(&self) -> Pod {
        if self.kind_fields.is_empty() { Pod::name(&self.kind_p) } else { Pod::Element(self.kind_p.clone(), self.kind_fields.clone()) }
    }

    /// A field of the kind, by its name.
    pub fn kind_field(&self, name: &str) -> Option<&Pod> {
        self.kind_fields.iter().find(|(n, _)| &**n == name).map(|(_, v)| v)
    }
}

// ---- ^Pod -------------------------------------------------------------------------------

/// A value as plain data. Derived per type by the templates.
pub trait ToPod {
    fn to_pod(&self) -> Pod;
    /// `Children` (Type System ch. 5): the values of its own type nested in this one, in
    /// field order. A derived type that nests itself writes its own; every other value
    /// nests none.
    fn children(&self) -> Array<Self>
    where
        Self: Sized + Clone,
    {
        Array::from(Vec::new())
    }
}

/// A value from plain data: an answer, a push, a first value, a root argument. Only a
/// World can hand a program data of the wrong type, so a mismatch is a [`Fault::answer`].
pub trait FromPod: Sized {
    fn from_pod(p: &Pod) -> Result<Self, Fault>;
}

/// What every derived `from_pod` gives on a mismatch.
pub fn mismatch<T>(want: &str, got: &Pod) -> Result<T, Fault> {
    Err(Fault::answer(format!("expected {want}, got {}", crate::print::show(got))))
}

/// `ToPod` and `FromPod` for a type that is one `Pod` variant, and for its whole value.
macro_rules! pod_leaf {
    ($t:ty, $want:literal, |$s:ident| $to:expr, $pat:pat $(if $guard:expr)? => $from:expr) => {
        impl ToPod for $t {
            fn to_pod(&self) -> Pod {
                let $s = self;
                $to
            }
        }
        impl FromPod for $t {
            fn from_pod(p: &Pod) -> Result<$t, Fault> {
                match p.structure() {
                    $pat $(if $guard)? => Ok($from),
                    other => mismatch($want, other),
                }
            }
        }
    };
}

pod_leaf!((), "unit", |_s| Pod::Unit, Pod::Unit => ());
pod_leaf!(bool, "a Bool", |s| Pod::Bool(*s), Pod::Bool(b) => *b);
pod_leaf!(Int, "an Int", |s| Pod::Int(s.clone()), Pod::Int(n) => n.clone());
pod_leaf!(Nat, "a Nat", |s| Pod::Int(s.as_int().clone()), Pod::Int(n) if !n.is_negative() => Nat::from_int(n.clone()).unwrap());
pod_leaf!(u8, "a U8", |s| Pod::int(i64::from(*s)), Pod::Int(n) if n.to_i64().is_some_and(|n| (0..256).contains(&n)) => n.to_i64().unwrap() as u8);
pod_leaf!(Float, "a Float", |s| Pod::Float(*s), Pod::Float(f) => *f);
pod_leaf!(char, "a Char", |s| Pod::Char(*s), Pod::Char(c) => *c);
pod_leaf!(Text, "a Text", |s| Pod::Text(s.clone()), Pod::Text(t) => t.clone());
pod_leaf!(Path, "a path", |s| Pod::Path(s.clone()), Pod::Path(p) => p.clone());

/// A cursor is plain data only on its way out (a `check` line's value, a transcript):
/// `Cursor(at=N)`, as it shows. It is opaque, so nothing reads one back.
impl ToPod for crate::collections::Cursor {
    fn to_pod(&self) -> Pod {
        Pod::record("Cursor", vec![("at", Pod::int(i64::try_from(self.at()).expect("a text over 2^63 bytes")))])
    }
}

impl ToPod for Pod {
    fn to_pod(&self) -> Pod {
        self.clone()
    }
}
impl FromPod for Pod {
    fn from_pod(p: &Pod) -> Result<Pod, Fault> {
        Ok(p.clone())
    }
}

impl<T: ToPod> ToPod for Option<T> {
    fn to_pod(&self) -> Pod {
        self.as_ref().map_or(Pod::Nil, |x| Pod::Some(Box::new(x.to_pod())))
    }
}
impl<T: FromPod> FromPod for Option<T> {
    fn from_pod(p: &Pod) -> Result<Option<T>, Fault> {
        match p.structure() {
            Pod::Nil => Ok(None),
            Pod::Some(x) => T::from_pod(x).map(Some),
            other => mismatch("an option", other),
        }
    }
}

/// One part of a sparse tuple (Type System ch. 2, "Bundles and sparse tuples"): the part's
/// value, or absent, `-`. An answer to a bundle of several events is a tuple of them, one
/// per event part, holding the parts that fired.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SparsePart<T>(pub Option<T>);

impl<T> SparsePart<T> {
    /// The part's value when it is there.
    pub fn present(&self) -> Option<&T> {
        self.0.as_ref()
    }
}

/// A part of a sparse tuple that is there.
pub fn sparse_present<T>(v: T) -> SparsePart<T> {
    SparsePart(Some(v))
}

/// A part of a sparse tuple that is not there.
pub fn sparse_absent<T>() -> SparsePart<T> {
    SparsePart(None)
}

impl<T: ToPod> ToPod for SparsePart<T> {
    fn to_pod(&self) -> Pod {
        self.0.as_ref().map_or(Pod::Absent, ToPod::to_pod)
    }
}
impl<T: FromPod> FromPod for SparsePart<T> {
    fn from_pod(p: &Pod) -> Result<SparsePart<T>, Fault> {
        match p {
            Pod::Absent => Ok(SparsePart(None)),
            other => T::from_pod(other).map(|v| SparsePart(Some(v))),
        }
    }
}

impl<T: ToPod> ToPod for Result<T, Error> {
    fn to_pod(&self) -> Pod {
        match self {
            Ok(x) => Pod::Ok(Box::new(x.to_pod())),
            Err(e) => Pod::Failed(Box::new(e.to_pod())),
        }
    }
}
impl<T: FromPod> FromPod for Result<T, Error> {
    fn from_pod(p: &Pod) -> Result<Result<T, Error>, Fault> {
        match p.structure() {
            Pod::Ok(x) => T::from_pod(x).map(Ok),
            Pod::Failed(e) => Error::from_pod(e).map(Err),
            other => mismatch("a ~ value", other),
        }
    }
}

impl ToPod for Error {
    fn to_pod(&self) -> Pod {
        Pod::record("Error", vec![("kind", self.kind()), ("message", Pod::Text(self.message_p.clone()))])
    }
}
impl FromPod for Error {
    fn from_pod(p: &Pod) -> Result<Error, Fault> {
        match (p.field("kind").map(Pod::structure), p.field("message").and_then(Pod::as_text)) {
            (Some(kind), Some(m)) => match Error::of_kind(kind, m.clone()) {
                Some(e) => Ok(e),
                None => mismatch("an Error", p),
            },
            _ => mismatch("an Error", p),
        }
    }
}

impl<T: ToPod> ToPod for Rc<T> {
    fn to_pod(&self) -> Pod {
        (**self).to_pod()
    }
}
impl<T: FromPod> FromPod for Rc<T> {
    fn from_pod(p: &Pod) -> Result<Rc<T>, Fault> {
        T::from_pod(p).map(Rc::new)
    }
}

impl<T: ToPod + Clone> ToPod for Array<T> {
    fn to_pod(&self) -> Pod {
        Pod::Array(self.iter().map(ToPod::to_pod).collect())
    }
}
impl<T: FromPod + Clone> FromPod for Array<T> {
    fn from_pod(p: &Pod) -> Result<Array<T>, Fault> {
        let Pod::Array(xs) = p.structure() else { return mismatch("an array", p) };
        xs.iter().map(T::from_pod).collect()
    }
}

impl<K: ToPod + Ord + Clone, V: ToPod + Clone> ToPod for Map<K, V> {
    fn to_pod(&self) -> Pod {
        Pod::Map(self.iter().map(|(k, v)| (k.to_pod(), v.to_pod())).collect())
    }
}
impl<K: FromPod + Ord + Clone, V: FromPod + Clone> FromPod for Map<K, V> {
    fn from_pod(p: &Pod) -> Result<Map<K, V>, Fault> {
        let Pod::Map(es) = p.structure() else { return mismatch("a map", p) };
        es.iter().map(|(k, v)| Ok((K::from_pod(k)?, V::from_pod(v)?))).collect()
    }
}

macro_rules! pod_tuple {
    ($($t:ident $i:tt),+) => {
        impl<$($t: ToPod),+> ToPod for ($($t,)+) {
            fn to_pod(&self) -> Pod {
                Pod::Tuple(vec![$(self.$i.to_pod()),+])
            }
        }
        impl<$($t: FromPod),+> FromPod for ($($t,)+) {
            fn from_pod(p: &Pod) -> Result<Self, Fault> {
                match p.structure() {
                    Pod::Tuple(xs) if xs.len() == [$($i),+].len() => Ok(($($t::from_pod(&xs[$i])?,)+)),
                    other => mismatch("a tuple", other),
                }
            }
        }
    };
}

pod_tuple!(A 0, B 1);
pod_tuple!(A 0, B 1, C 2);
pod_tuple!(A 0, B 1, C 2, D 3);
pod_tuple!(A 0, B 1, C 2, D 3, E 4);
pod_tuple!(A 0, B 1, C 2, D 3, E 4, F 5);
