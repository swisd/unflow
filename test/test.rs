type ADDR16 = u16;
type Size = usize;
type Enum = u32;

pub struct Object {
    name: String,
    data: String,
    loc: ADDR16,
    size: Size,
    type_: Enum,
    parent: Option<Box<Object>>,
    children: Vec<Box<Object>>,
    next: Option<Box<Object>>,
    prev: Option<Box<Object>>,
    first: Option<Box<Object>>,
    last: Option<Box<Object>>,
    flags: Enum,
}
impl Object {
    fn new(name: String, data: String, loc: ADDR16, size: Size, type_: Enum, parent: Option<Box<Object>>, children: Vec<Box<Object>>, next: Option<Box<Object>>, prev: Option<Box<Object>>, first: Option<Box<Object>>, last: Option<Box<Object>>, flags: Enum) -> Object {
        Object { name: name, data: data, loc: loc, size: size, type_: type_, parent: parent, children: children, next: next, prev: prev, first: first, last: last, flags: flags }
    }
    fn repr(&self) {
        message!("\n", "<Object> {} at {}", self.name, self.loc);
    }
}

pub struct Param {
    name: String,
    data: Object,
}

impl Param {
    fn new(name: String, data: Object) -> Param {
        Param { name: name, data: data }
    }
}