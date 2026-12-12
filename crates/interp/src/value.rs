//! Runtime values.
//!
//! Primitives are stored unboxed and keep their type tag, so a value held
//! in an `Object` slot is its own box (`Int` 1 and `Double` 1 stay
//! different). Strings are immutable UTF-16. Everything else is a shared
//! reference.
//!
//! `List`, `Map`, `StringBuilder` follow the B4J wrapper model: a variable
//! holds a *wrapper* (`Rc<RefCell<Option<inner>>>`) that is uninitialised
//! while it holds `None`; `Initialize` stores a fresh inner object in it.
//! Converting a wrapper to `Object` unwraps it (an uninitialised one becomes
//! `Null`), and converting back wraps the inner object in a new wrapper,
//! as B4J does with `getObject` / `ConvertToWrapper`. That is also why
//! printing depends on the static type: a `List` prints as
//! `(ArrayList) [1, 2]`, the same list held in an `Object` as `[1, 2]`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use ferro_mir::{Program, RecordField, RecordId, Ty};

use crate::number::{java_double_to_string, java_float_to_string};
#[cfg(test)]
use crate::strings::to_rust;
use crate::strings::to_utf16;

/// A Java String. The text is built first, then shared without copying.
pub type Str = Rc<Vec<u16>>;
pub type Shared<T> = Rc<RefCell<T>>;
pub type Wrapper<T> = Rc<RefCell<Option<T>>>;

/// How a list may be changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    /// `java.util.ArrayList`.
    Growable,
    /// `Arrays.asList`: elements can be set, the size cannot change.
    FixedSize,
    /// `SubList`: `Collections.unmodifiableList(parent.subList(a, b))`, a
    /// read-only view of the parent.
    ReadOnly,
}

impl ListKind {
    /// `getClass().getName()`.
    pub fn class_name(self) -> &'static str {
        match self {
            ListKind::Growable => "java.util.ArrayList",
            ListKind::FixedSize => "java.util.Arrays$ArrayList",
            ListKind::ReadOnly => "java.util.Collections$UnmodifiableRandomAccessList",
        }
    }

    /// `getClass().getSimpleName()`, the prefix a `List` prints with.
    pub fn simple_name(self) -> &'static str {
        match self {
            ListKind::Growable | ListKind::FixedSize => "ArrayList",
            ListKind::ReadOnly => "UnmodifiableRandomAccessList",
        }
    }
}

/// A `SubList` view: `len` elements of `parent` from `from`, valid while
/// the parent's modification count is still `expected` (Java `modCount`).
#[derive(Debug)]
struct SubView {
    parent: ListRef,
    from: usize,
    len: usize,
    expected: u64,
}

#[derive(Debug)]
pub struct ListObj {
    pub kind: ListKind,
    /// The elements, shared with the array for a fixed-size list made from
    /// a reference array. Empty and unused for a view.
    items: Shared<Vec<Value>>,
    /// The array's runtime component type when `items` is an array's
    /// storage: stores are checked against it (`ArrayStoreException`).
    pub elem: Option<Ty>,
    /// Structural modifications so far (Java `modCount`).
    mod_count: std::cell::Cell<u64>,
    view: Option<SubView>,
}

pub const CONCURRENT_MODIFICATION: &str = "java.util.ConcurrentModificationException";

impl ListObj {
    pub fn new(items: Vec<Value>, kind: ListKind) -> ListObj {
        ListObj::shared(Rc::new(RefCell::new(items)), kind, None)
    }

    pub fn shared(items: Shared<Vec<Value>>, kind: ListKind, elem: Option<Ty>) -> ListObj {
        ListObj {
            kind,
            items,
            elem,
            mod_count: std::cell::Cell::new(0),
            view: None,
        }
    }

    /// A read-only view of `parent[from..to]` (bounds already checked, so
    /// a parent view is still valid). A view of a view points straight at
    /// the underlying list, as Java's `SubList` does (it keeps the root
    /// list): views never chain, however often a program takes a `SubList`
    /// of a `SubList`.
    pub fn view(parent: &ListRef, from: usize, to: usize) -> ListObj {
        let (root, offset) = match &parent.view {
            Some(v) => (v.parent.clone(), v.from),
            None => (parent.clone(), 0),
        };
        let expected = root.mod_count.get();
        ListObj {
            kind: ListKind::ReadOnly,
            items: Rc::new(RefCell::new(Vec::new())),
            elem: None,
            mod_count: std::cell::Cell::new(0),
            view: Some(SubView {
                parent: root,
                from: offset + from,
                len: to - from,
                expected,
            }),
        }
    }

    /// The storage and the range this list covers. A view whose parent was
    /// structurally modified raises `ConcurrentModificationException`.
    fn resolve(&self) -> Result<(Shared<Vec<Value>>, usize, usize), Exc> {
        match &self.view {
            None => {
                let len = self.items.borrow().len();
                Ok((self.items.clone(), 0, len))
            }
            Some(v) => {
                // The parent is never a view itself (see `view`).
                if v.parent.mod_count.get() != v.expected {
                    return Err(Exc::bare(CONCURRENT_MODIFICATION));
                }
                Ok((v.parent.items.clone(), v.from, v.len))
            }
        }
    }

    pub fn len(&self) -> Result<usize, Exc> {
        Ok(self.resolve()?.2)
    }

    pub fn to_vec(&self) -> Result<Vec<Value>, Exc> {
        let (items, from, len) = self.resolve()?;
        let mut copy = Vec::new();
        try_grow(&mut copy, len)?;
        copy.extend_from_slice(&items.borrow()[from..from + len]);
        Ok(copy)
    }

    pub fn get(&self, i: usize) -> Result<Option<Value>, Exc> {
        let (items, from, len) = self.resolve()?;
        let items = items.borrow();
        Ok((i < len).then(|| items[from + i].clone()))
    }

    /// The own storage, for changes. A view has none: callers refuse
    /// changes through a view first, so reaching here is a bug.
    pub fn storage(&self) -> Result<&Shared<Vec<Value>>, Exc> {
        match self.view {
            None => Ok(&self.items),
            Some(_) => Err(Exc::internal("change through a read-only view")),
        }
    }

    /// Records a structural modification (it invalidates sub-list views).
    pub fn modified(&self) {
        self.mod_count.set(self.mod_count.get() + 1);
    }
}

pub type ListRef = Rc<ListObj>;
pub type MapRef = Shared<OrderedMap>;
pub type SbRef = Shared<Vec<u16>>;

#[derive(Debug)]
pub struct ArrayObj {
    /// The element type of the innermost arrays.
    pub elem: Ty,
    /// As in Java, an array of rank n > 1 is an array of arrays of rank
    /// n - 1 (its rows), which can be shared, replaced or `Null`.
    pub rank: usize,
    pub items: Shared<Vec<Value>>,
}

impl ArrayObj {
    /// The type of the elements: the base type, or for a rank above 1 the
    /// type of the rows.
    pub fn item_ty(&self) -> Ty {
        if self.rank > 1 {
            Ty::Array(Box::new(self.elem.clone()), (self.rank - 1) as u8)
        } else {
            self.elem.clone()
        }
    }
}

/// A `Type` record: a Java object whose fields exist from the start (with
/// Java defaults) and whose `IsInitialized` becomes true at `Initialize`.
#[derive(Debug)]
pub struct RecordObj {
    pub id: RecordId,
    pub initialized: std::cell::Cell<bool>,
    pub fields: RefCell<Vec<Value>>,
}

/// A runtime error or the value of `LastException`, named after the Java
/// exception B4J raises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exc {
    pub kind: &'static str,
    /// `None` for an exception without a message (`toString` is then the
    /// kind alone).
    pub message: Option<String>,
    /// The exception this one wraps (Java `getCause`).
    pub cause: Option<Box<Exc>>,
}

pub const RUNTIME: &str = "java.lang.RuntimeException";
pub const NUMBER_FORMAT: &str = "java.lang.NumberFormatException";
pub const INDEX_OUT_OF_BOUNDS: &str = "java.lang.IndexOutOfBoundsException";
pub const ARRAY_INDEX_OUT_OF_BOUNDS: &str = "java.lang.ArrayIndexOutOfBoundsException";
pub const STRING_INDEX_OUT_OF_BOUNDS: &str = "java.lang.StringIndexOutOfBoundsException";
pub const ARITHMETIC: &str = "java.lang.ArithmeticException";
pub const CLASS_CAST: &str = "java.lang.ClassCastException";
pub const UNSUPPORTED: &str = "java.lang.UnsupportedOperationException";
pub const STACK_OVERFLOW: &str = "java.lang.StackOverflowError";
pub const NULL_POINTER: &str = "java.lang.NullPointerException";
pub const ILLEGAL_ARGUMENT: &str = "java.lang.IllegalArgumentException";
pub const NEGATIVE_ARRAY_SIZE: &str = "java.lang.NegativeArraySizeException";
pub const OUT_OF_MEMORY: &str = "java.lang.OutOfMemoryError";
pub const NO_SUCH_FIELD: &str = "java.lang.NoSuchFieldException";
pub const NO_SUCH_ELEMENT: &str = "java.util.NoSuchElementException";
pub const UNSUPPORTED_ENCODING: &str = "java.io.UnsupportedEncodingException";
pub const ILLEGAL_STATE: &str = "java.lang.IllegalStateException";
pub const PATTERN_SYNTAX: &str = "java.util.regex.PatternSyntaxException";
pub const PARSE: &str = "java.text.ParseException";
/// Not a Java exception: the program broke the MIR contract.
pub const INTERNAL: &str = "ferro.InternalError";
/// Not a Java exception: a run-time refusal of something FerroBASIC does
/// not reproduce yet (such as a real time zone's rules, or a system
/// property the JVM defines). Like an `Error`, `Catch` does not catch it,
/// so that a program never goes on with a different answer.
pub const NOT_SUPPORTED: &str = "ferro.NotSupportedError";
pub const ARRAY_STORE: &str = "java.lang.ArrayStoreException";

impl Exc {
    pub fn new(kind: &'static str, message: impl Into<String>) -> Exc {
        Exc {
            kind,
            message: Some(message.into()),
            cause: None,
        }
    }

    pub fn bare(kind: &'static str) -> Exc {
        Exc {
            kind,
            message: None,
            cause: None,
        }
    }

    /// Java `new X(cause)`: its message is the cause's `toString`. Only
    /// for exceptions the runtime caught as `Exception`, so never an
    /// `Error` (which `Catch` would then catch, through its wrapper).
    pub fn caused_by(kind: &'static str, cause: Exc) -> Exc {
        debug_assert!(!cause.is_error(), "wrapping {}", cause.kind);
        Exc {
            kind,
            message: Some(cause.to_java_string()),
            cause: Some(Box::new(cause)),
        }
    }

    /// What a `Catch` sees in `LastException`: jCore's `BA.setLastException`
    /// keeps the innermost cause.
    pub fn innermost(mut self) -> Exc {
        while let Some(cause) = self.cause.take() {
            self = *cause;
        }
        self
    }

    /// `Object should first be initialized (List).`
    pub fn not_initialized(what: &str) -> Exc {
        Exc::new(
            RUNTIME,
            format!("Object should first be initialized ({what})."),
        )
    }

    /// The JDK message of `Objects.checkIndex`.
    pub fn index(kind: &'static str, index: i64, length: usize) -> Exc {
        Exc::new(
            kind,
            format!("Index {index} out of bounds for length {length}"),
        )
    }

    pub fn internal(message: impl Into<String>) -> Exc {
        Exc::new(INTERNAL, message)
    }

    /// Whether this is a Java `Error` (or an interpreter bug) rather than an
    /// `Exception`: a `catch (Exception e)` in the runtime lets it through.
    pub fn is_error(&self) -> bool {
        matches!(
            self.kind,
            STACK_OVERFLOW | OUT_OF_MEMORY | INTERNAL | NOT_SUPPORTED
        )
    }

    /// Java `Throwable.toString`: what `LastException.Message` returns.
    pub fn to_java_string(&self) -> String {
        match &self.message {
            Some(m) => format!("{}: {m}", self.kind),
            None => self.kind.to_string(),
        }
    }

    /// `getClass().getSimpleName()`.
    pub fn simple_name(&self) -> &'static str {
        self.kind.rsplit('.').next().unwrap_or(self.kind)
    }
}

/// Java's longest String or StringBuilder, in UTF-16 code units.
pub const MAX_STRING: usize = i32::MAX as usize;

/// `java.lang.OutOfMemoryError: Java heap space`.
pub fn out_of_memory() -> Exc {
    Exc::new(OUT_OF_MEMORY, "Java heap space")
}

/// Makes room for `extra` more elements. A failed allocation raises
/// `OutOfMemoryError` instead of aborting the process.
pub fn try_grow<T>(v: &mut Vec<T>, extra: usize) -> Result<(), Exc> {
    v.try_reserve(extra).map_err(|_| out_of_memory())
}

/// [`try_grow`] for text, which also stops at Java's length limit.
pub fn try_grow_text(v: &mut Vec<u16>, extra: usize) -> Result<(), Exc> {
    if v.len().saturating_add(extra) > MAX_STRING {
        return Err(out_of_memory());
    }
    try_grow(v, extra)
}

/// Checks that `bytes` more could be allocated now, before work whose
/// allocations cannot fail gracefully (many small objects). A check, not a
/// guarantee.
pub fn check_room(bytes: usize) -> Result<(), Exc> {
    Vec::<u8>::new()
        .try_reserve_exact(bytes)
        .map_err(|_| out_of_memory())
}

/// A copy of `s`, or `OutOfMemoryError`.
pub fn try_copy_text(s: &[u16]) -> Result<Vec<u16>, Exc> {
    let mut copy = Vec::new();
    try_grow_text(&mut copy, s.len())?;
    copy.extend_from_slice(s);
    Ok(copy)
}

#[derive(Debug, Clone)]
pub enum Value {
    Null,
    Bool(bool),
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Char(u16),
    Str(Str),
    List(Wrapper<ListRef>),
    Map(Wrapper<MapRef>),
    Sb(Wrapper<SbRef>),
    /// `LastException`; `None` is an uninitialised exception.
    Exc(Option<Rc<Exc>>),
    Array(Rc<ArrayObj>),
    Record(Rc<RecordObj>),
    /// `Map.Keys` (`true`) or `Map.Values`, with the map's modification
    /// count when it was taken ([`OrderedMap::mod_count`]): a `For Each`
    /// over it raises `ConcurrentModificationException` at its next item
    /// once a key was added or removed.
    View(MapRef, bool, u32),
    /// A plain `java.lang.Object`, which `Dim o As Object` creates: it has
    /// only an identity.
    Plain(Rc<()>),
    /// A `Matcher` wrapper; `None` until `Regex.Matcher` assigns one. Only
    /// the Matcher inside changes (at `Find`), so copies of the wrapper
    /// share it as in Java.
    Matcher(Option<Rc<RefCell<crate::java_regex::Matcher>>>),
}

impl Value {
    pub fn str(s: &str) -> Value {
        Value::Str(Rc::new(to_utf16(s)))
    }

    pub fn from_utf16(s: Vec<u16>) -> Value {
        Value::Str(Rc::new(s))
    }

    #[cfg(test)]
    pub fn new_list(items: Vec<Value>, kind: ListKind) -> Value {
        Value::List(Rc::new(RefCell::new(Some(Rc::new(ListObj::new(
            items, kind,
        ))))))
    }

    pub fn new_array(elem: Ty, rank: usize, items: Vec<Value>) -> Value {
        Value::Array(Rc::new(ArrayObj {
            elem,
            rank,
            items: Rc::new(RefCell::new(items)),
        }))
    }

    pub fn new_map(map: OrderedMap) -> Value {
        Value::Map(Rc::new(RefCell::new(Some(Rc::new(RefCell::new(map))))))
    }

    pub fn is_number(&self) -> bool {
        matches!(
            self,
            Value::Byte(_)
                | Value::Short(_)
                | Value::Int(_)
                | Value::Long(_)
                | Value::Float(_)
                | Value::Double(_)
        )
    }

    /// The value of a number box as a Java `doubleValue()`.
    pub fn number_f64(&self) -> Option<f64> {
        Some(match *self {
            Value::Byte(v) => v as f64,
            Value::Short(v) => v as f64,
            Value::Int(v) => v as f64,
            Value::Long(v) => v as f64,
            Value::Float(v) => v as f64,
            Value::Double(v) => v,
            _ => return None,
        })
    }

    /// The value of an integer box (`longValue()`).
    pub fn integer_i64(&self) -> Option<i64> {
        Some(match *self {
            Value::Byte(v) => v as i64,
            Value::Short(v) => v as i64,
            Value::Int(v) => v as i64,
            Value::Long(v) => v,
            Value::Char(v) => v as i64,
            _ => return None,
        })
    }
}

/// A Java `LinkedHashMap`: insertion order, replacing a value keeps the
/// key's position, keys compare with Java `equals` (see [`HKey`]).
///
/// A List key is found as Java finds it: by its key when it was put (Java's
/// stored hash), then by `equals` with its contents now. A List changed
/// after it was put is not found by its old contents, nor by its new ones;
/// an entry put with the old contents then joins it under the same key, as
/// in a Java bucket, and the older entry moves to `stale`.
#[derive(Debug, Default)]
pub struct OrderedMap {
    /// Removed entries leave a hole until the next positional access, or
    /// until there are more holes than entries.
    entries: Vec<Option<(Value, Value)>>,
    index: HashMap<HKey, usize>,
    /// Entries whose key a later entry took in `index`, oldest first: each
    /// has a List key that has changed since it was put. Empty unless a
    /// program changes a List it used as a key.
    stale: Vec<(HKey, usize)>,
    /// The key each entry whose key is a List, Map or StringBuilder had
    /// when it was put, by slot, in increasing order: the key of such an
    /// object can change afterwards (its contents, or a new `Initialize`).
    /// A removed entry's stays until the next compaction, so that removing
    /// stays O(1).
    kept: Vec<(usize, HKey)>,
    live: usize,
    cursor: Cursor,
    /// Java's `modCount`: how many times a key was added or removed, or the
    /// map cleared. Replacing a value does not count (recording run 24:
    /// `map_keys_set_in_for_each`).
    mod_count: u32,
}

/// Where [`OrderedMap::find`] found an entry: its slot in `entries`, and
/// for a stale entry its position in `stale`.
#[derive(Debug, Clone, Copy)]
enum Found {
    Stale(usize, usize),
    Index(usize),
}

impl Found {
    fn slot(self) -> usize {
        match self {
            Found::Stale(_, slot) | Found::Index(slot) => slot,
        }
    }
}

/// The state behind `GetKeyAt` and `GetValueAt`. B4J's map (`MyMap`) keeps
/// an iterator, the index it stands at, and the entry it last returned, and
/// that state shows through: an index past the end raises
/// `NoSuchElementException` after the iterator has moved, and a negative
/// index returns the entry last returned (see [`OrderedMap::positional`]).
#[derive(Debug, Default)]
struct Cursor {
    /// The iterator: the position of the next entry it returns. Every
    /// change to the map drops it.
    next: Option<usize>,
    /// The index the iterator stands at; kept when the iterator is dropped.
    position: i32,
    /// The entry last returned.
    current: Option<Current>,
}

#[derive(Debug)]
enum Current {
    /// Still in the map, at this slot: its value is the current one.
    Slot(usize),
    /// Removed since: Java's entry keeps its key and its last value.
    Removed(Value, Value),
}

impl OrderedMap {
    pub fn len(&self) -> usize {
        self.live
    }

    pub fn mod_count(&self) -> u32 {
        self.mod_count
    }

    /// Where the entry for `key`, whose key is `h`, is: in `stale` (at this
    /// position) or in `index`, in Java's bucket order (oldest first).
    fn find(&self, key: &Value, h: &HKey) -> Result<Option<Found>, Exc> {
        // Only a List's key can have changed since it was put.
        let same = |slot: usize| -> Result<bool, Exc> {
            match (h, &self.entries[slot]) {
                (HKey::List(_), Some((k, _))) => java_equals(key, k),
                (_, entry) => Ok(entry.is_some()),
            }
        };
        for (at, (old, slot)) in self.stale.iter().enumerate() {
            if old == h && same(*slot)? {
                return Ok(Some(Found::Stale(at, *slot)));
            }
        }
        match self.index.get(h) {
            Some(&slot) if same(slot)? => Ok(Some(Found::Index(slot))),
            _ => Ok(None),
        }
    }

    pub fn get(&self, key: &Value) -> Result<Option<&Value>, Exc> {
        let Some(found) = self.find(key, &HKey::of(key)?)? else {
            return Ok(None);
        };
        Ok(self.entries[found.slot()].as_ref().map(|(_, v)| v))
    }

    pub fn contains(&self, key: &Value) -> Result<bool, Exc> {
        Ok(self.find(key, &HKey::of(key)?)?.is_some())
    }

    /// Returns the previous value.
    pub fn put(&mut self, key: Value, value: Value) -> Result<Option<Value>, Exc> {
        self.cursor.next = None;
        let h = HKey::of(&key)?;
        if let Some(found) = self.find(&key, &h)?
            && let Some((_, v)) = self.entries[found.slot()].as_mut()
        {
            return Ok(Some(std::mem::replace(v, value)));
        }
        // Every reservation comes first: a failure changes nothing.
        try_grow(&mut self.entries, 1)?;
        self.index.try_reserve(1).map_err(|_| out_of_memory())?;
        let keep = matches!(key, Value::List(_) | Value::Map(_) | Value::Sb(_));
        if keep {
            try_grow(&mut self.kept, 1)?;
        }
        let older = self.index.get(&h).copied();
        if older.is_some() {
            try_grow(&mut self.stale, 1)?;
        }
        if keep {
            self.kept.push((self.entries.len(), h.clone()));
        }
        if let Some(older) = older {
            // A List key that has changed holds `h`: it moves aside.
            self.stale.push((h.clone(), older));
        }
        self.index.insert(h, self.entries.len());
        self.entries.push(Some((key, value)));
        self.live += 1;
        self.mod_count = self.mod_count.wrapping_add(1);
        Ok(None)
    }

    pub fn remove(&mut self, key: &Value) -> Result<Option<Value>, Exc> {
        self.cursor.next = None;
        let h = HKey::of(key)?;
        let i = match self.find(key, &h)? {
            None => return Ok(None),
            Some(Found::Stale(at, slot)) => {
                self.stale.remove(at);
                slot
            }
            Some(Found::Index(slot)) => {
                self.index.remove(&h);
                slot
            }
        };
        let Some((k, v)) = self.entries[i].take() else {
            return Ok(None);
        };
        if matches!(self.cursor.current, Some(Current::Slot(c)) if c == i) {
            self.cursor.current = Some(Current::Removed(k, v.clone()));
        }
        self.live -= 1;
        self.mod_count = self.mod_count.wrapping_add(1);
        if self.live == 0 {
            self.entries.clear();
            self.kept.clear();
        } else if self.entries.len() - self.live > self.live.max(8) {
            // Each compaction follows at least as many removals as it
            // moves entries, so removing stays O(1) amortised.
            self.compact();
        }
        Ok(Some(v))
    }

    pub fn clear(&mut self) {
        self.cursor.next = None;
        // Java counts a `clear` even of an empty map.
        self.mod_count = self.mod_count.wrapping_add(1);
        if let Some(Current::Slot(i)) = self.cursor.current
            && let Some((k, v)) = self.entries[i].take()
        {
            self.cursor.current = Some(Current::Removed(k, v));
        }
        self.entries.clear();
        self.index.clear();
        self.stale.clear();
        self.kept.clear();
        self.live = 0;
    }

    /// Removes the holes, in time proportional to the entries (not to the
    /// index's capacity), allocating nothing.
    fn compact(&mut self) {
        if self.entries.len() != self.live {
            if let Some(Current::Slot(i)) = &mut self.cursor.current {
                *i = self.entries[..*i].iter().flatten().count();
            }
            // Only the live keys move: their positions are updated in place,
            // in order. A key that can change is the one kept when it was
            // put; an entry not at its key in `index` is a stale one. The
            // keys kept for removed entries go.
            const REMOVED: usize = usize::MAX;
            let mut next_kept = 0;
            let mut i = 0;
            for (j, entry) in self.entries.iter().enumerate() {
                let kept = match self.kept.get_mut(next_kept) {
                    Some((slot, h)) if *slot == j => {
                        next_kept += 1;
                        Some((slot, &*h))
                    }
                    _ => None,
                };
                let Some((k, _)) = entry else {
                    if let Some((slot, _)) = kept {
                        *slot = REMOVED;
                    }
                    continue;
                };
                let computed;
                let h = match kept {
                    Some((slot, h)) => {
                        *slot = i;
                        h
                    }
                    None => {
                        computed = HKey::shallow(k);
                        &computed
                    }
                };
                match self.index.get_mut(h) {
                    Some(at) if *at == j => *at = i,
                    _ => {
                        if let Some((_, at)) = self.stale.iter_mut().find(|(_, at)| *at == j) {
                            *at = i;
                        }
                    }
                }
                i += 1;
            }
            self.kept.retain(|(slot, _)| *slot != REMOVED);
            self.entries.retain(Option::is_some);
        }
    }

    /// A copy of the entries, keys or values (`part`), in order.
    pub fn snapshot<T>(&self, part: impl Fn(&(Value, Value)) -> T) -> Result<Vec<T>, Exc> {
        let mut copy = Vec::new();
        try_grow(&mut copy, self.live)?;
        copy.extend(self.iter().map(part));
        Ok(copy)
    }

    /// `GetKeyAt(index)` / `GetValueAt(index)`, as B4J's `MyMap.getEntry`:
    /// the iterator moves on when `index` is the next one, and otherwise
    /// starts again and walks `index + 1` entries.
    pub fn positional(&mut self, index: i32) -> Result<(Value, Value), Exc> {
        self.compact();
        let live = self.live;
        let c = &mut self.cursor;
        if let Some(next) = c.next {
            if c.position == index {
            } else if c.position == index.wrapping_sub(1) {
                if next >= live {
                    return Err(Exc::bare(NO_SUCH_ELEMENT));
                }
                c.current = Some(Current::Slot(next));
                c.next = Some(next + 1);
                c.position = index;
            } else {
                c.next = None;
            }
        }
        if c.next.is_none() {
            if let Ok(n) = usize::try_from(index) {
                if n >= live {
                    // It returned every entry before running out.
                    if live > 0 {
                        c.current = Some(Current::Slot(live - 1));
                    }
                    c.next = Some(live);
                    return Err(Exc::bare(NO_SUCH_ELEMENT));
                }
                c.current = Some(Current::Slot(n));
                c.next = Some(n + 1);
            } else {
                c.next = Some(0);
            }
            c.position = index;
        }
        match &c.current {
            Some(Current::Slot(i)) => self.entries[*i]
                .clone()
                .ok_or_else(|| Exc::internal("map cursor")),
            Some(Current::Removed(k, v)) => Ok((k.clone(), v.clone())),
            None => Err(Exc::bare(NULL_POINTER)),
        }
    }

    /// The entry at a position, in insertion order.
    pub fn entry_at(&mut self, i: usize) -> Option<(Value, Value)> {
        self.compact();
        self.entries.get(i).cloned().flatten()
    }

    pub fn iter(&self) -> impl Iterator<Item = &(Value, Value)> {
        self.entries.iter().flatten()
    }

    #[cfg(test)]
    pub fn slots(&self) -> usize {
        self.entries.len()
    }
}

// Dropping without recursion. By default, dropping a Value drops what it
// holds, recursively: a long linked list of records, or Lists nested
// 100,000 deep, overflowed the stack. Instead, a container that is about
// to be freed moves the values only it holds onto a work list, and they
// are freed from there, one at a time. The work list reuses the storage of
// the containers being freed, so freeing needs no memory of its own when
// memory has run out.

impl Drop for ListObj {
    fn drop(&mut self) {
        let mut work = Vec::new();
        self.take_values(&mut work);
        dismantle(work);
    }
}

impl Drop for OrderedMap {
    fn drop(&mut self) {
        let mut work = Vec::new();
        self.take_values(&mut work);
        dismantle(work);
    }
}

impl Drop for ArrayObj {
    fn drop(&mut self) {
        let mut work = Vec::new();
        take_items(&mut self.items, &mut work);
        dismantle(work);
    }
}

impl Drop for RecordObj {
    fn drop(&mut self) {
        let mut work = Vec::new();
        absorb(&mut work, std::mem::take(self.fields.get_mut()));
        dismantle(work);
    }
}

impl ListObj {
    fn take_values(&mut self, work: &mut Vec<Value>) {
        take_items(&mut self.items, work);
        if let Some(mut view) = self.view.take()
            && let Some(parent) = Rc::get_mut(&mut view.parent)
        {
            // A view's parent is never a view (see `ListObj::view`).
            take_items(&mut parent.items, work);
        }
    }
}

impl OrderedMap {
    fn take_values(&mut self, work: &mut Vec<Value>) {
        let removed = match self.cursor.current.take() {
            Some(Current::Removed(k, v)) => Some((k, v)),
            _ => None,
        };
        let entries = std::mem::take(&mut self.entries);
        for (k, v) in entries.into_iter().flatten().chain(removed) {
            for value in [k, v] {
                if holds_values(&value) {
                    if work.try_reserve(1).is_ok() {
                        work.push(value);
                    } else {
                        // Out of memory even to free: leak it rather than abort.
                        std::mem::forget(value);
                    }
                }
            }
        }
    }
}

/// Frees the values on `work`: each one first gives up the values only it
/// holds, so freeing it does not recurse.
fn dismantle(mut work: Vec<Value>) {
    while let Some(mut v) = work.pop() {
        take_values(&mut v, &mut work);
    }
}

/// Moves the values that only `v` holds onto `work`.
fn take_values(v: &mut Value, work: &mut Vec<Value>) {
    match v {
        Value::List(w) => {
            if let Some(cell) = Rc::get_mut(w)
                && let Some(list) = cell.get_mut()
                && let Some(list) = Rc::get_mut(list)
            {
                list.take_values(work);
            }
        }
        Value::Map(w) => {
            if let Some(cell) = Rc::get_mut(w)
                && let Some(map) = cell.get_mut()
                && let Some(map) = Rc::get_mut(map)
            {
                map.get_mut().take_values(work);
            }
        }
        Value::View(map, ..) => {
            if let Some(map) = Rc::get_mut(map) {
                map.get_mut().take_values(work);
            }
        }
        Value::Array(a) => {
            if let Some(a) = Rc::get_mut(a) {
                take_items(&mut a.items, work);
            }
        }
        Value::Record(r) => {
            if let Some(r) = Rc::get_mut(r) {
                absorb(work, std::mem::take(r.fields.get_mut()));
            }
        }
        _ => {}
    }
}

fn take_items(items: &mut Shared<Vec<Value>>, work: &mut Vec<Value>) {
    if let Some(items) = Rc::get_mut(items) {
        absorb(work, std::mem::take(items.get_mut()));
    }
}

/// Whether a value can hold other values.
fn holds_values(v: &Value) -> bool {
    matches!(
        v,
        Value::List(_) | Value::Map(_) | Value::View(..) | Value::Array(_) | Value::Record(_)
    )
}

/// Moves the values in `values` that can hold others onto `work`, and frees
/// the rest (numbers, Strings, StringBuilders, exceptions) at once. The
/// values go into `work`, or `work` goes into `values` if only that has room
/// for both, so this usually allocates nothing (and `work` grows by
/// doubling otherwise); if memory has run out even for that, the values are
/// leaked rather than aborting.
fn absorb(work: &mut Vec<Value>, mut values: Vec<Value>) {
    values.retain(holds_values);
    if values.is_empty() {
        return;
    }
    if work.capacity() - work.len() < values.len() && values.capacity() - values.len() >= work.len()
    {
        std::mem::swap(work, &mut values);
    }
    if work.try_reserve(values.len()).is_ok() {
        work.append(&mut values);
    } else {
        std::mem::forget(values);
    }
}

/// A hashable key with Java `equals` semantics for boxes and Strings:
/// different box types are different keys, Doubles compare by
/// `doubleToLongBits` (NaN equals NaN, 0.0 differs from -0.0). A List is
/// keyed by its elements, as Java's `ArrayList.hashCode` and `equals` key
/// it (`level0/list_as_map_key`): the key is taken when the entry is put,
/// so a List changed afterwards is no longer found by itself, as in Java.
/// Other objects, Maps included, compare by identity, as B4J keys a Map
/// (`level0/map_as_map_key`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HKey {
    Null,
    Bool(bool),
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(u32),
    Double(u64),
    Char(u16),
    Str(Str),
    /// A List's elements, flattened: a List inside it is its elements
    /// between [`HKey::ListStart`] and [`HKey::ListEnd`], so a key never
    /// nests, and hashing, comparing and dropping it never recurse.
    List(Vec<HKey>),
    /// Only inside [`HKey::List`]: where a nested List starts.
    ListStart,
    /// Only inside [`HKey::List`]: where a nested List ends.
    ListEnd,
    Ref(usize),
}

fn ptr<T: ?Sized>(rc: &Rc<T>) -> usize {
    Rc::as_ptr(rc) as *const u8 as usize
}

impl HKey {
    /// The key of `v`. A List nested deeper than [`MAX_EQUALS_DEPTH`] (less
    /// the depth of a [`java_equals`] it is keyed inside), or one that
    /// contains itself, raises `StackOverflowError`, as Java's recursive
    /// `ArrayList.hashCode` does.
    pub fn of(v: &Value) -> Result<HKey, Exc> {
        let Value::List(w) = v else {
            return Ok(HKey::shallow(v));
        };
        let Some(list) = w.borrow().clone() else {
            return Ok(HKey::Null);
        };
        let base = EQUALS_DEPTH.get();
        if base >= MAX_EQUALS_DEPTH {
            return Err(Exc::bare(STACK_OVERFLOW));
        }
        // The Lists being walked, outermost first, each with the position
        // of its next item. No Rust recursion, and no copy of the items.
        let mut open: Vec<(ListRef, usize)> = vec![(list, 0)];
        let mut keys = Vec::new();
        while let Some((list, next)) = open.last_mut() {
            let Some(item) = list.get(*next)? else {
                open.pop();
                if !open.is_empty() {
                    try_grow(&mut keys, 1)?;
                    keys.push(HKey::ListEnd);
                }
                continue;
            };
            *next += 1;
            try_grow(&mut keys, 1)?;
            let inner = match &item {
                Value::List(w) => w.borrow().clone(),
                _ => None,
            };
            match inner {
                Some(inner) => {
                    if base + open.len() >= MAX_EQUALS_DEPTH {
                        return Err(Exc::bare(STACK_OVERFLOW));
                    }
                    keys.push(HKey::ListStart);
                    open.push((inner, 0));
                }
                None => keys.push(HKey::shallow(&item)),
            }
        }
        Ok(HKey::List(keys))
    }

    /// The key of anything but an initialised List.
    fn shallow(v: &Value) -> HKey {
        match v {
            Value::Null => HKey::Null,
            Value::Bool(b) => HKey::Bool(*b),
            Value::Byte(x) => HKey::Byte(*x),
            Value::Short(x) => HKey::Short(*x),
            Value::Int(x) => HKey::Int(*x),
            Value::Long(x) => HKey::Long(*x),
            Value::Float(x) => HKey::Float(if x.is_nan() { 0x7fc0_0000 } else { x.to_bits() }),
            Value::Double(x) => HKey::Double(if x.is_nan() {
                0x7ff8_0000_0000_0000
            } else {
                x.to_bits()
            }),
            Value::Char(c) => HKey::Char(*c),
            Value::Str(s) => HKey::Str(s.clone()),
            Value::List(w) => w
                .borrow()
                .as_ref()
                .map_or(HKey::Null, |l| HKey::Ref(ptr(l))),
            Value::Map(w) => w
                .borrow()
                .as_ref()
                .map_or(HKey::Null, |m| HKey::Ref(ptr(m))),
            Value::Sb(w) => w
                .borrow()
                .as_ref()
                .map_or(HKey::Null, |s| HKey::Ref(ptr(s))),
            Value::Exc(e) => e.as_ref().map_or(HKey::Null, |e| HKey::Ref(ptr(e))),
            Value::Array(a) => HKey::Ref(ptr(a)),
            Value::Plain(p) => HKey::Ref(ptr(p)),
            Value::Record(r) => HKey::Ref(ptr(r)),
            Value::View(m, keys, _) => HKey::Ref(ptr(m) + *keys as usize),
            Value::Matcher(m) => m.as_ref().map_or(HKey::Null, |m| HKey::Ref(ptr(m))),
        }
    }
}

/// How deep `equals` may go into nested collections before raising
/// `StackOverflowError`, as Java's recursive `ArrayList.equals` does on
/// deep or self-containing lists (`a.Add(a)`, `b.Add(b)`, `a = b`). Java's
/// limit depends on the JVM's stack; the recording machine compares 2000
/// levels and overflows by 5000 (`level0/deep_equals`, deviation D2).
const MAX_EQUALS_DEPTH: usize = 3000;

thread_local! {
    /// The depth a [`java_equals`] started inside another one starts at.
    static EQUALS_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Java `equals` on boxed values. Lists and maps compare by content, as
/// `ArrayList.equals` and `AbstractMap.equals` do; other objects by identity.
///
/// Runs on an explicit work list (no Rust recursion) in Java's order:
/// depth first, elements left to right, so the first difference or the
/// overflow is found where Java finds it.
pub fn java_equals(a: &Value, b: &Value) -> Result<bool, Exc> {
    enum Work {
        Pair(Value, Value, usize),
        /// A map key missing from the other map.
        Unequal,
    }
    // A map lookup inside the comparison may compare List keys in turn
    // (`OrderedMap::find`): that comparison goes on from this depth, as it
    // would on Java's one stack.
    let mut work = vec![Work::Pair(a.clone(), b.clone(), EQUALS_DEPTH.get())];
    while let Some(item) = work.pop() {
        let (a, b, depth) = match item {
            Work::Pair(a, b, depth) => (a, b, depth),
            Work::Unequal => return Ok(false),
        };
        // The outermost pair is at depth 0: `MAX_EQUALS_DEPTH` levels compare.
        if depth >= MAX_EQUALS_DEPTH {
            return Err(Exc::bare(STACK_OVERFLOW));
        }
        match (&a, &b) {
            (Value::List(x), Value::List(y)) => {
                let (x, y) = (x.borrow().clone(), y.borrow().clone());
                match (x, y) {
                    (Some(x), Some(y)) => {
                        if Rc::ptr_eq(&x, &y) {
                            continue;
                        }
                        let (x, y) = (x.to_vec()?, y.to_vec()?);
                        if x.len() != y.len() {
                            return Ok(false);
                        }
                        for (p, q) in x.into_iter().zip(y).rev() {
                            work.push(Work::Pair(p, q, depth + 1));
                        }
                    }
                    (None, None) => {}
                    _ => return Ok(false),
                }
            }
            (Value::Map(x), Value::Map(y)) => {
                let (x, y) = (x.borrow().clone(), y.borrow().clone());
                match (x, y) {
                    (Some(x), Some(y)) => {
                        if Rc::ptr_eq(&x, &y) {
                            continue;
                        }
                        let xs = x.borrow().snapshot(Clone::clone)?;
                        if xs.len() != y.borrow().len() {
                            return Ok(false);
                        }
                        let mut pending = Vec::with_capacity(xs.len());
                        for (k, v) in xs {
                            let outer = EQUALS_DEPTH.replace(depth + 1);
                            let found = y.borrow().get(&k).map(|w| w.cloned());
                            EQUALS_DEPTH.set(outer);
                            pending.push(match found? {
                                Some(w) => Work::Pair(v, w, depth + 1),
                                None => Work::Unequal,
                            });
                        }
                        work.extend(pending.into_iter().rev());
                    }
                    (None, None) => {}
                    _ => return Ok(false),
                }
            }
            _ => {
                if HKey::of(&a)? != HKey::of(&b)? {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}

/// The package of a lone module: the one a new B4J project gets
/// (`Build1=Default,b4j.example`), as in the recorder's projects.
pub const DEFAULT_PACKAGE: &str = "b4j.example";

/// Java `getClass().getName()` of a value held in an `Object`.
pub fn java_class_name(v: &Value, program: &Program) -> Option<String> {
    Some(match v {
        Value::Null => return None,
        Value::Plain(_) => "java.lang.Object".into(),
        Value::Bool(_) => "java.lang.Boolean".into(),
        Value::Byte(_) => "java.lang.Byte".into(),
        Value::Short(_) => "java.lang.Short".into(),
        Value::Int(_) => "java.lang.Integer".into(),
        Value::Long(_) => "java.lang.Long".into(),
        Value::Float(_) => "java.lang.Float".into(),
        Value::Double(_) => "java.lang.Double".into(),
        Value::Char(_) => "java.lang.Character".into(),
        Value::Str(_) => "java.lang.String".into(),
        Value::List(w) => w.borrow().as_ref()?.kind.class_name().into(),
        Value::Map(w) => {
            w.borrow().as_ref()?;
            "anywheresoftware.b4a.objects.collections.Map$MyMap".into()
        }
        Value::Sb(w) => {
            w.borrow().as_ref()?;
            "java.lang.StringBuilder".into()
        }
        Value::Exc(e) => e.as_ref()?.kind.into(),
        Value::Array(a) => {
            let mut s = "[".repeat(a.rank.max(1));
            s.push_str(&array_descriptor(&a.elem));
            s
        }
        Value::Record(r) => record_class_name(r.id, program),
        Value::View(_, true, _) => "java.util.LinkedHashMap$LinkedKeySet".into(),
        Value::View(_, false, _) => "java.util.LinkedHashMap$LinkedValues".into(),
        Value::Matcher(m) => {
            m.as_ref()?;
            "java.util.regex.Matcher".into()
        }
    })
}

/// Java's name of a Type's class: a static class nested in its module's
/// class, named in lower case after an underscore: `b4j.example.main$_point`
/// (`level0/record_get_type`), `b4j.example.module2$_pt` for a Type of
/// `Module2` (recording run 25: `module_type_unqualified`).
pub fn record_class_name(id: RecordId, program: &Program) -> String {
    let record = program.records.get(id.0 as usize);
    format!(
        "{}.{}$_{}",
        program.package.as_deref().unwrap_or(DEFAULT_PACKAGE),
        program
            .module_name(record.map_or(0, |rec| rec.module))
            .to_lowercase(),
        record.map_or(String::new(), |rec| rec.name.to_lowercase())
    )
}

/// The JDK's `ClassCastException` message for a cast of an object of class
/// `from` to class `to`, with where each class is loaded, as JDK 11 and
/// later give it (`SharedRuntime::generate_class_cast_message`): "class
/// [[I cannot be cast to class java.util.List ([[I and java.util.List are
/// in module java.base of loader 'bootstrap')" (recording run 25:
/// `level0/exception_message_class_cast`). The JDK's classes are in
/// `java.base`; the program's and its libraries' are in the unnamed module
/// of the application class loader.
pub fn class_cast_message(from: &str, to: &str) -> String {
    let (at_from, at_to) = (class_location(from), class_location(to));
    let location = if at_from == at_to {
        format!("{from} and {to} are in {at_from}")
    } else {
        format!("{from} is in {at_from}; {to} is in {at_to}")
    };
    format!("class {from} cannot be cast to class {to} ({location})")
}

/// Where the JDK says a class is loaded from: an array class is where its
/// element class is, and one of a primitive type is in `java.base`.
fn class_location(name: &str) -> &'static str {
    const JAVA_BASE: &str = "module java.base of loader 'bootstrap'";
    let class = if name.starts_with('[') {
        let elem = name.trim_start_matches('[');
        match elem.strip_prefix('L').and_then(|e| e.strip_suffix(';')) {
            Some(class) => class,
            None => return JAVA_BASE,
        }
    } else {
        name
    };
    if class.starts_with("java.") {
        JAVA_BASE
    } else {
        "unnamed module of loader 'app'"
    }
}

/// Java's name of an array class: `[I`, `[[Ljava.lang.String;`.
pub fn array_class_name(elem: &Ty, rank: u8) -> String {
    let mut s = "[".repeat(rank.max(1) as usize);
    s.push_str(&array_descriptor(elem));
    s
}

fn array_descriptor(elem: &Ty) -> String {
    match elem {
        Ty::Boolean => "Z".into(),
        Ty::Byte => "B".into(),
        Ty::Short => "S".into(),
        Ty::Int => "I".into(),
        Ty::Long => "J".into(),
        Ty::Float => "F".into(),
        Ty::Double => "D".into(),
        Ty::Char => "C".into(),
        Ty::String => "Ljava.lang.String;".into(),
        Ty::List => "Ljava.util.List;".into(),
        Ty::Map => "Ljava.util.Map;".into(),
        _ => "Ljava.lang.Object;".into(),
    }
}

/// How many collections and records may be nested in one another while
/// printing, before `StackOverflowError`: Java's `toString` recurses, like
/// `equals` (see [`MAX_EQUALS_DEPTH`]). The recording machine prints 5000
/// levels and overflows by 10000 (`level0/deep_printing`, deviation D2).
const MAX_PRINT_DEPTH: usize = 7000;

/// Java `String.valueOf(object)` of a value held in an `Object` (so a
/// collection prints without its wrapper's prefix and a Double keeps its
/// `.0`). Self-containing collections print `(this Collection)` /
/// `(this Map)`. Fails like Java's `toString` does, e.g. on a sub-list
/// whose parent changed.
pub fn raw_to_string(v: &Value, program: &Program, out: &mut Vec<u16>) -> Result<(), Exc> {
    Printer::new(program, out).run(Print::Raw(v.clone()))
}

/// `AbsObjectWrapper.toString`: what a `List`, `Map`, `StringBuilder` or
/// `Exception` *variable* prints: `(ArrayList) [1, 2]`, `(MyMap) {a=1}`,
/// `(List) Not initialized`. The prefix is the inner object's simple class
/// name (`(UnmodifiableRandomAccessList)` for a `SubList`). A Java `null`
/// wrapper reference (a field of a record that was never initialised)
/// prints `null`.
pub fn wrapper_to_string(v: &Value, program: &Program, out: &mut Vec<u16>) -> Result<(), Exc> {
    Printer::new(program, out).run(Print::Wrapper(v.clone()))
}

/// The ids of the collections and records being printed, outermost first.
type Seen = Vec<usize>;

/// What is left to print, on a work list rather than the Rust stack. A
/// collection is one job that prints an element at a time, so the list is
/// only as long as the nesting is deep.
enum Print<'p> {
    /// `String.valueOf` of a value.
    Raw(Value),
    /// `AbsObjectWrapper.toString` of a value, which starts over: its
    /// object does not know which collections enclose the wrapper.
    Wrapper(Value),
    /// The end of a `Wrapper`: back to the enclosing collections.
    Restore(Seen),
    /// A collection's elements from `next` on, then `]`.
    Items { items: Vec<Value>, next: usize },
    /// A Map's keys and values from `next` on (two per entry), then `}`.
    Entries {
        entries: Vec<(Value, Value)>,
        next: usize,
    },
    /// A record's fields from `next` on, then `]`.
    Fields {
        fields: &'p [RecordField],
        values: Vec<Value>,
        next: usize,
    },
}

struct Printer<'p, 'o> {
    program: &'p Program,
    out: &'o mut Vec<u16>,
    jobs: Vec<Print<'p>>,
    seen: Seen,
    /// Collections and records entered and not yet left, across wrappers.
    depth: usize,
}

impl<'p, 'o> Printer<'p, 'o> {
    fn new(program: &'p Program, out: &'o mut Vec<u16>) -> Printer<'p, 'o> {
        Printer {
            program,
            out,
            jobs: Vec::new(),
            seen: Vec::new(),
            depth: 0,
        }
    }

    fn run(mut self, first: Print<'p>) -> Result<(), Exc> {
        self.jobs.push(first);
        while let Some(job) = self.jobs.pop() {
            match job {
                Print::Raw(v) => self.raw(&v)?,
                Print::Wrapper(v) => self.wrapper(v)?,
                Print::Restore(seen) => self.seen = seen,
                Print::Items { mut items, next } => {
                    if next == items.len() {
                        self.put("]")?;
                        self.leave();
                        continue;
                    }
                    if next > 0 {
                        self.put(", ")?;
                    }
                    let item = std::mem::replace(&mut items[next], Value::Null);
                    // The rest waits below the element's own jobs.
                    self.jobs.push(Print::Items {
                        items,
                        next: next + 1,
                    });
                    self.element(&item, "(this Collection)")?;
                }
                Print::Entries { mut entries, next } => {
                    if next == 2 * entries.len() {
                        self.put("}")?;
                        self.leave();
                        continue;
                    }
                    let (k, v) = &mut entries[next / 2];
                    let item = if next % 2 == 0 {
                        if next > 0 {
                            self.put(", ")?;
                        }
                        std::mem::replace(k, Value::Null)
                    } else {
                        self.put("=")?;
                        std::mem::replace(v, Value::Null)
                    };
                    self.jobs.push(Print::Entries {
                        entries,
                        next: next + 1,
                    });
                    self.element(&item, "(this Map)")?;
                }
                Print::Fields {
                    fields,
                    mut values,
                    next,
                } => {
                    // `IsInitialized` is field 1; `next` is field `next + 2`.
                    // A line break follows every third field, before the
                    // separator (and before `]` after the last one).
                    if (next + 1) % 3 == 0 {
                        self.put("\n")?;
                    }
                    let Some(field) = fields.get(next).filter(|_| next < values.len()) else {
                        self.put("]")?;
                        self.leave();
                        continue;
                    };
                    self.put(", ")?;
                    self.put(&field.name)?;
                    self.put("=")?;
                    let value = std::mem::replace(&mut values[next], Value::Null);
                    self.jobs.push(Print::Fields {
                        fields,
                        values,
                        next: next + 1,
                    });
                    if is_wrapper_type(&field.ty) {
                        self.wrapper(value)?;
                    } else {
                        self.element(&value, "(this Collection)")?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Appends text; very long text raises `OutOfMemoryError`.
    fn put(&mut self, s: &str) -> Result<(), Exc> {
        try_grow_text(self.out, s.encode_utf16().count())?;
        self.out.extend(s.encode_utf16());
        Ok(())
    }

    fn put_units(&mut self, s: &[u16]) -> Result<(), Exc> {
        try_grow_text(self.out, s.len())?;
        self.out.extend_from_slice(s);
        Ok(())
    }

    /// Starts printing a collection or record, as `id`.
    fn enter(&mut self, id: usize) -> Result<(), Exc> {
        if self.depth >= MAX_PRINT_DEPTH {
            return Err(Exc::bare(STACK_OVERFLOW));
        }
        self.seen.push(id);
        self.depth += 1;
        Ok(())
    }

    fn leave(&mut self) {
        self.seen.pop();
        self.depth -= 1;
    }

    /// An element: `this` if it is a collection being printed.
    fn element(&mut self, v: &Value, this: &str) -> Result<(), Exc> {
        if identity(v).is_some_and(|id| self.seen.contains(&id)) {
            self.put(this)
        } else {
            self.raw(v)
        }
    }

    fn raw(&mut self, v: &Value) -> Result<(), Exc> {
        match v {
            Value::Null => self.put("null")?,
            Value::Bool(b) => self.put(if *b { "true" } else { "false" })?,
            Value::Byte(x) => self.put(&x.to_string())?,
            Value::Short(x) => self.put(&x.to_string())?,
            Value::Int(x) => self.put(&x.to_string())?,
            Value::Long(x) => self.put(&x.to_string())?,
            Value::Float(x) => self.put(&java_float_to_string(*x))?,
            Value::Double(x) => self.put(&java_double_to_string(*x))?,
            Value::Char(c) => self.put_units(&[*c])?,
            Value::Str(s) => self.put_units(s)?,
            Value::List(w) => match w.borrow().clone() {
                None => self.put("null")?,
                Some(l) => self.sequence(l.to_vec()?, ptr(&l))?,
            },
            Value::Map(w) => match w.borrow().clone() {
                None => self.put("null")?,
                Some(m) => {
                    let entries = m.borrow().snapshot(Clone::clone)?;
                    self.enter(ptr(&m))?;
                    self.put("{")?;
                    self.jobs.push(Print::Entries { entries, next: 0 });
                }
            },
            Value::Sb(w) => match w.borrow().as_ref() {
                None => self.put("null")?,
                Some(sb) => self.put_units(&sb.borrow())?,
            },
            Value::Exc(e) => match e {
                None => self.put("null")?,
                // `Throwable.toString`, without building it first.
                Some(e) => {
                    self.put(e.kind)?;
                    if let Some(message) = &e.message {
                        self.put(": ")?;
                        self.put(message)?;
                    }
                }
            },
            Value::Array(a) => {
                // Java prints the identity hash code, which no test can compare.
                let mut name = "[".repeat(a.rank.max(1));
                name.push_str(&array_descriptor(&a.elem));
                self.put(&format!("{name}@{:x}", identity_hash(ptr(a))))?;
            }
            // So does `Object.toString`, for a plain `Object`.
            Value::Plain(p) => {
                self.put(&format!("java.lang.Object@{:x}", identity_hash(ptr(p))))?;
            }
            Value::Record(r) => self.record(r)?,
            // What B4J prints for a Matcher is not known yet. The checker
            // refuses converting one, but a record can still hold one.
            Value::Matcher(_) => {
                return Err(Exc::new(
                    NOT_SUPPORTED,
                    "printing a Matcher is not supported yet: what B4J prints for it is not known",
                ));
            }
            Value::View(m, keys, _) => {
                let items = m
                    .borrow()
                    .snapshot(|(k, v)| if *keys { k.clone() } else { v.clone() })?;
                self.sequence(items, ptr(m))?;
            }
        }
        Ok(())
    }

    /// `[a, b, c]`, as `AbstractCollection.toString` prints it.
    fn sequence(&mut self, items: Vec<Value>, id: usize) -> Result<(), Exc> {
        self.enter(id)?;
        self.put("[")?;
        self.jobs.push(Print::Items { items, next: 0 });
        Ok(())
    }

    /// The `toString` B4X generates for a `Type`, jCore's `BA.TypeToString`:
    /// `[IsInitialized=true, Name=abc, Price=1.5\n, Tags=null]`, with a line
    /// break after every third field (recording `level0/record_printing`).
    fn record(&mut self, r: &Rc<RecordObj>) -> Result<(), Exc> {
        let Some(rec) = self.program.records.get(r.id.0 as usize) else {
            return self.put("[]");
        };
        let mut values = Vec::new();
        try_grow(&mut values, r.fields.borrow().len())?;
        values.extend_from_slice(&r.fields.borrow());
        self.enter(ptr(r))?;
        self.put("[IsInitialized=")?;
        self.put(if r.initialized.get() { "true" } else { "false" })?;
        self.jobs.push(Print::Fields {
            fields: &rec.fields,
            values,
            next: 0,
        });
        Ok(())
    }

    fn wrapper(&mut self, v: Value) -> Result<(), Exc> {
        // The wrapper's type, and its object's simple class name if any.
        let wrapper = match &v {
            Value::List(w) => Some(("List", w.borrow().as_ref().map(|l| l.kind.simple_name()))),
            Value::Map(w) => Some(("Map", w.borrow().is_some().then_some("MyMap"))),
            Value::Sb(w) => Some((
                "StringBuilder",
                w.borrow().is_some().then_some("StringBuilder"),
            )),
            Value::Exc(e) => Some(("Exception", e.as_ref().map(|e| e.simple_name()))),
            _ => None,
        };
        match wrapper {
            Some((short, None)) => {
                return self.put(&format!("({short}) Not initialized"));
            }
            Some((_, Some(simple))) => self.put(&format!("({simple}) "))?,
            None => {}
        }
        let enclosing = std::mem::take(&mut self.seen);
        self.jobs.push(Print::Restore(enclosing));
        self.jobs.push(Print::Raw(v));
        Ok(())
    }
}

/// The hash `Object.toString` prints after `@`, derived from the address
/// as a stand-in for Java's identity hash: it changes from run to run, so no
/// recording compares it.
fn identity_hash(address: usize) -> usize {
    (address >> 4) & 0x7fff_ffff
}

fn identity(v: &Value) -> Option<usize> {
    match v {
        Value::List(w) => w.borrow().as_ref().map(ptr),
        Value::Map(w) => w.borrow().as_ref().map(ptr),
        Value::Record(r) => Some(ptr(r)),
        _ => None,
    }
}

pub fn is_wrapper_type(ty: &Ty) -> bool {
    matches!(ty, Ty::List | Ty::Map | Ty::StringBuilder | Ty::Exception)
}

/// The text of a `String` value (`null` for Null), shared.
pub fn utf16_of(v: &Value) -> Str {
    match v {
        Value::Str(s) => s.clone(),
        _ => Rc::new(to_utf16("null")),
    }
}

/// The Rust text of a `String` value (`null` for Null).
#[cfg(test)]
pub fn text_of(v: &Value) -> String {
    match v {
        Value::Str(s) => to_rust(s),
        _ => "null".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_cast_messages_say_where_each_class_is() {
        assert_eq!(
            class_cast_message("[[I", "java.util.List"),
            "class [[I cannot be cast to class java.util.List ([[I and java.util.List are in \
             module java.base of loader 'bootstrap')"
        );
        assert_eq!(
            class_cast_message("b4j.example.main$_a", "java.lang.Comparable"),
            "class b4j.example.main$_a cannot be cast to class java.lang.Comparable \
             (b4j.example.main$_a is in unnamed module of loader 'app'; java.lang.Comparable is \
             in module java.base of loader 'bootstrap')"
        );
        assert_eq!(
            class_cast_message("[Lb4j.example.main$_a;", "b4j.example.main$_b"),
            "class [Lb4j.example.main$_a; cannot be cast to class b4j.example.main$_b \
             ([Lb4j.example.main$_a; and b4j.example.main$_b are in unnamed module of loader 'app')"
        );
    }

    fn list(items: &[i32]) -> Value {
        Value::new_list(
            items.iter().map(|&i| Value::Int(i)).collect(),
            ListKind::Growable,
        )
    }

    fn push(list: &Value, item: Value) {
        let Value::List(w) = list else {
            panic!("not a list")
        };
        let l = w.borrow().clone().unwrap();
        l.storage().unwrap().borrow_mut().push(item);
        l.modified();
    }

    fn found(m: &OrderedMap, key: &Value) -> Option<i32> {
        match m.get(key).unwrap() {
            Some(Value::Int(i)) => Some(*i),
            _ => None,
        }
    }

    /// The modification count follows Java's `modCount`: adding or removing
    /// a key and `Clear` (even of an empty map) count; replacing a value,
    /// removing a missing key and positional reads do not.
    #[test]
    fn map_mod_count() {
        let mut m = OrderedMap::default();
        let n = |m: &OrderedMap| m.mod_count();
        m.put(Value::str("a"), Value::Int(1)).unwrap();
        m.put(Value::str("b"), Value::Int(2)).unwrap();
        assert_eq!(n(&m), 2);
        m.put(Value::str("a"), Value::Int(10)).unwrap();
        assert_eq!(n(&m), 2);
        m.remove(&Value::str("zz")).unwrap();
        m.positional(1).unwrap();
        m.entry_at(0);
        assert_eq!(n(&m), 2);
        m.remove(&Value::str("a")).unwrap();
        assert_eq!(n(&m), 3);
        m.clear();
        m.clear();
        assert_eq!(n(&m), 5);
    }

    /// Lists are keyed by their contents; one changed after it was put is
    /// found as Java's `HashMap` finds it: by its old key, then by its
    /// contents now. Compaction keeps every entry where it is.
    #[test]
    fn list_keys_follow_java_buckets() {
        let mut m = OrderedMap::default();
        let a = list(&[1]);
        m.put(a.clone(), Value::Int(1)).unwrap();
        assert_eq!(found(&m, &list(&[1])), Some(1));
        push(&a, Value::Int(2));
        assert_eq!(found(&m, &a), None);
        assert_eq!(found(&m, &list(&[1])), None);
        // Put with the old contents: a new entry, under the same key.
        m.put(list(&[1]), Value::Int(2)).unwrap();
        assert_eq!(m.len(), 2);
        assert_eq!(found(&m, &list(&[1])), Some(2));
        for i in 10..40 {
            m.put(Value::Int(i), Value::Int(i)).unwrap();
            m.remove(&Value::Int(i)).unwrap();
        }
        assert_eq!(found(&m, &list(&[1])), Some(2));
        let values: Vec<_> = m.iter().map(|(_, v)| HKey::of(v).unwrap()).collect();
        assert_eq!(values, [HKey::Int(1), HKey::Int(2)]);
        // Back to its old contents, `a` is first in the bucket again.
        let Value::List(w) = &a else { unreachable!() };
        w.borrow()
            .clone()
            .unwrap()
            .storage()
            .unwrap()
            .borrow_mut()
            .pop();
        assert_eq!(found(&m, &list(&[1])), Some(1));
        assert_eq!(
            m.remove(&a).unwrap().map(|v| HKey::of(&v).unwrap()),
            Some(HKey::Int(1))
        );
        assert_eq!(found(&m, &list(&[1])), Some(2));
        assert_eq!(m.len(), 1);
    }

    /// Keys that can change keep the key they were put with: compaction
    /// finds every entry, whether its List changed, its Map variable was
    /// initialised again, or entries around it were removed.
    #[test]
    fn compaction_keeps_keys_that_change() {
        let mut m = OrderedMap::default();
        let map_key = Value::new_map(OrderedMap::default());
        let lists: Vec<Value> = (0..20).map(|i| list(&[i])).collect();
        m.put(map_key.clone(), Value::Int(-1)).unwrap();
        for (i, l) in lists.iter().enumerate() {
            m.put(l.clone(), Value::Int(i as i32)).unwrap();
            m.put(Value::Int(100 + i as i32), Value::Int(100 + i as i32))
                .unwrap();
        }
        // The Map variable gets a new Map; one List changes.
        let Value::Map(w) = &map_key else {
            unreachable!()
        };
        *w.borrow_mut() = Some(Rc::new(RefCell::new(OrderedMap::default())));
        push(&lists[19], Value::Int(0));
        // Removing every other List and every Int key compacts.
        for (i, l) in lists.iter().enumerate().filter(|(i, _)| i % 2 == 0) {
            assert!(m.remove(l).unwrap().is_some(), "{i}");
        }
        for i in 0..20 {
            m.remove(&Value::Int(100 + i)).unwrap();
        }
        assert!(m.slots() < 41, "no compaction: {} slots", m.slots());
        assert_eq!(m.len(), 11);
        // The Map key and the changed List are found by no key now, but
        // are still in the map, in order; the others are found.
        assert_eq!(found(&m, &map_key), None);
        assert_eq!(found(&m, &lists[19]), None);
        assert!(matches!(m.entry_at(0), Some((_, Value::Int(-1)))));
        for (n, i) in (1..20).step_by(2).enumerate() {
            assert!(matches!(m.entry_at(n + 1), Some((_, Value::Int(v))) if v == i as i32));
            if i != 19 {
                assert_eq!(found(&m, &lists[i]), Some(i as i32));
            }
        }
        // Removing the rest one by one empties it cleanly.
        let keys: Vec<Value> = m.iter().map(|(k, _)| k.clone()).collect();
        for k in &keys {
            let _ = m.remove(k).unwrap();
        }
        assert_eq!(m.len(), 2);
        m.clear();
        assert_eq!((m.len(), m.kept.len(), m.stale.len()), (0, 0, 0));
    }

    /// Nested Lists are keys of their own: `[[1]]`, `[1]`, `[[], []]` and
    /// `[[[]]]` differ, and Lists equal by contents are one key.
    #[test]
    fn nested_list_keys() {
        let nest = |inner: Vec<Value>| Value::new_list(inner, ListKind::Growable);
        let keys = [
            nest(vec![list(&[1])]),
            list(&[1]),
            nest(vec![list(&[]), list(&[])]),
            nest(vec![nest(vec![list(&[])])]),
            nest(vec![list(&[]), Value::Int(1)]),
            nest(vec![list(&[1])]),
        ];
        let hashed: Vec<HKey> = keys.iter().map(|k| HKey::of(k).unwrap()).collect();
        for (i, a) in hashed.iter().enumerate() {
            for (j, b) in hashed.iter().enumerate() {
                assert_eq!(
                    a == b,
                    i == j || (i, j) == (0, 5) || (i, j) == (5, 0),
                    "{i} {j}"
                );
            }
        }
    }

    /// A key nested as deep as Java allows is built, hashed, compared and
    /// dropped without recursion: this runs on a test thread's small stack.
    #[test]
    fn deep_list_keys_need_no_stack() {
        let mut deep = list(&[]);
        for _ in 1..MAX_EQUALS_DEPTH {
            deep = Value::new_list(vec![deep], ListKind::Growable);
        }
        let mut m = OrderedMap::default();
        m.put(deep.clone(), Value::Int(1)).unwrap();
        assert_eq!(found(&m, &deep), Some(1));
        let deeper = Value::new_list(vec![deep], ListKind::Growable);
        let e = m.put(deeper, Value::Int(2)).unwrap_err();
        assert_eq!(e.kind, STACK_OVERFLOW);
    }

    /// A List that holds itself has no key: Java's `hashCode` overflows.
    #[test]
    fn a_list_holding_itself_cannot_be_a_key() {
        let a = list(&[]);
        push(&a, a.clone());
        let mut m = OrderedMap::default();
        let e = m.put(a.clone(), Value::Int(1)).unwrap_err();
        assert_eq!(e.kind, STACK_OVERFLOW);
        // Break the cycle, so the test does not leak it.
        let Value::List(w) = &a else { unreachable!() };
        w.borrow()
            .clone()
            .unwrap()
            .storage()
            .unwrap()
            .borrow_mut()
            .clear();
    }

    #[test]
    fn removed_map_entries_are_compacted() {
        let mut m = OrderedMap::default();
        m.put(Value::str("first"), Value::Int(0)).unwrap();
        for i in 1..10_000 {
            m.put(Value::Int(i), Value::Int(i)).unwrap();
            m.remove(&Value::Int(i - 1)).unwrap();
            assert!(m.slots() <= 2 * m.len() + 9, "{} slots", m.slots());
        }
        let keys: Vec<HKey> = m.iter().map(|(k, _)| HKey::of(k).unwrap()).collect();
        assert_eq!(
            keys,
            [HKey::of(&Value::str("first")).unwrap(), HKey::Int(9_999)]
        );
        assert!(matches!(
            m.get(&Value::Int(9_999)),
            Ok(Some(Value::Int(9_999)))
        ));
        assert!(matches!(m.entry_at(1), Some((Value::Int(9_999), _))));
    }

    #[test]
    fn text_stops_at_java_length_limit() {
        let mut text = vec![0u16; 4];
        assert!(try_grow_text(&mut text, MAX_STRING - 3).is_err_and(|e| e.kind == OUT_OF_MEMORY));
        assert!(try_grow_text(&mut text, usize::MAX).is_err());
        assert!(try_grow_text(&mut text, 10).is_ok());
        let mut huge: Vec<Value> = Vec::new();
        assert!(try_grow(&mut huge, usize::MAX / 2).is_err_and(|e| e.kind == OUT_OF_MEMORY));
    }
}
