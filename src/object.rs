use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};

use crate::ast::*;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ObjectType {
    Integer,
    Boolean,
    Null,
    ReturnValue,
    Error,
    Function,
    String,
    Builtin,
    Array,
    Hash,
}

impl fmt::Display for ObjectType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ObjectType::Integer => write!(f, "Integer"),
            ObjectType::Boolean => write!(f, "Boolean"),
            ObjectType::Null => write!(f, "Null"),
            ObjectType::ReturnValue => write!(f, "ReturnValue"),
            ObjectType::Error => write!(f, "Error"),
            ObjectType::Function => write!(f, "Function"),
            ObjectType::String => write!(f, "String"),
            ObjectType::Builtin => write!(f, "Builtin"),
            ObjectType::Array => write!(f, "Array"),
            ObjectType::Hash => write!(f, "Hash"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HashKey {
    pub obj_type: ObjectType,
    pub value: u64,
}

// Main Object enum
#[derive(Debug, Clone)]
pub enum Object {
    Integer(i64),
    Boolean(bool),
    Null,
    ReturnValue(Box<Object>),
    Error(String),
    Function(Function),
    String(String),
    Builtin(BuiltinFunction),
    Array(Vec<Object>),
    Hash(HashObject),
}

impl Object {
    pub fn object_type(&self) -> ObjectType {
        match self {
            Object::Integer(_) => ObjectType::Integer,
            Object::Boolean(_) => ObjectType::Boolean,
            Object::Null => ObjectType::Null,
            Object::ReturnValue(_) => ObjectType::ReturnValue,
            Object::Error(_) => ObjectType::Error,
            Object::Function(_) => ObjectType::Function,
            Object::String(_) => ObjectType::String,
            Object::Builtin(_) => ObjectType::Builtin,
            Object::Array(_) => ObjectType::Array,
            Object::Hash(_) => ObjectType::Hash,
        }
    }

    pub fn inspect(&self) -> String {
        match self {
            Object::Integer(val) => val.to_string(),
            Object::Boolean(val) => val.to_string(),
            Object::Null => "null".to_string(),
            Object::ReturnValue(val) => val.inspect(),
            Object::Error(msg) => format!("ERROR: {}", msg),
            Object::Function(f) => f.inspect(),
            Object::String(s) => s.clone(),
            Object::Builtin(_) => "builtin function".to_string(),
            Object::Array(elements) => {
                let strs: Vec<String> = elements.iter().map(|e| e.inspect()).collect();
                format!("[{}]", strs.join(", "))
            }
            Object::Hash(h) => h.inspect(),
        }
    }

    pub fn hash_key(&self) -> Option<HashKey> {
        match self {
            Object::Integer(val) => Some(HashKey {
                obj_type: ObjectType::Integer,
                value: *val as u64,
            }),
            Object::Boolean(val) => Some(HashKey {
                obj_type: ObjectType::Boolean,
                value: if *val { 1 } else { 0 },
            }),
            Object::String(s) => {
                use std::collections::hash_map::DefaultHasher;
                let mut hasher = DefaultHasher::new();
                s.hash(&mut hasher);
                Some(HashKey {
                    obj_type: ObjectType::String,
                    value: hasher.finish(),
                })
            }
            _ => None,
        }
    }
}

// Function object
#[derive(Debug, Clone)]
pub struct Function {
    pub parameters: Vec<Identifier>,
    pub body: BlockStatement,
    pub env: Environment,
}

impl Function {
    pub fn inspect(&self) -> String {
        let params: Vec<String> = self.parameters.iter().map(|p| p.string()).collect();
        format!("fn({}) {{\n{}\n}}", params.join(", "), self.body.string())
    }
}

// Builtin function type
pub type BuiltinFn = fn(&[Object]) -> Object;

#[derive(Clone)]
pub struct BuiltinFunction {
    pub name: String,
    pub func: BuiltinFn,
}

impl fmt::Debug for BuiltinFunction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Builtin({})", self.name)
    }
}

// Hash object
#[derive(Debug, Clone)]
pub struct HashPair {
    pub key: Object,
    pub value: Object,
}

#[derive(Debug, Clone)]
pub struct HashObject {
    pub pairs: HashMap<HashKey, HashPair>,
}

impl HashObject {
    pub fn inspect(&self) -> String {
        let pairs: Vec<String> = self
            .pairs
            .values()
            .map(|pair| format!("{}: {}", pair.key.inspect(), pair.value.inspect()))
            .collect();
        format!("{{{}}}", pairs.join(", "))
    }
}

// Environment for variable storage
#[derive(Debug, Clone)]
pub struct Environment {
    store: HashMap<String, Object>,
    outer: Option<Box<Environment>>,
}

impl Environment {
    pub fn new() -> Self {
        Environment {
            store: HashMap::new(),
            outer: None,
        }
    }

    pub fn new_enclosed(outer: Environment) -> Self {
        Environment {
            store: HashMap::new(),
            outer: Some(Box::new(outer)),
        }
    }

    pub fn get(&self, name: &str) -> Option<Object> {
        if let Some(obj) = self.store.get(name) {
            Some(obj.clone())
        } else if let Some(outer) = &self.outer {
            outer.get(name)
        } else {
            None
        }
    }

    pub fn set(&mut self, name: String, val: Object) {
        self.store.insert(name, val);
    }
}

// Built-in functions
pub fn get_builtin_by_name(name: &str) -> Option<Object> {
    match name {
        "len" => Some(Object::Builtin(BuiltinFunction {
            name: "len".to_string(),
            func: builtin_len,
        })),
        "puts" => Some(Object::Builtin(BuiltinFunction {
            name: "puts".to_string(),
            func: builtin_puts,
        })),
        "first" => Some(Object::Builtin(BuiltinFunction {
            name: "first".to_string(),
            func: builtin_first,
        })),
        "last" => Some(Object::Builtin(BuiltinFunction {
            name: "last".to_string(),
            func: builtin_last,
        })),
        "rest" => Some(Object::Builtin(BuiltinFunction {
            name: "rest".to_string(),
            func: builtin_rest,
        })),
        "push" => Some(Object::Builtin(BuiltinFunction {
            name: "push".to_string(),
            func: builtin_push,
        })),
        _ => None,
    }
}

fn builtin_len(args: &[Object]) -> Object {
    if args.len() != 1 {
        return Object::Error(format!(
            "wrong number of arguments. got={}, want=1",
            args.len()
        ));
    }

    match &args[0] {
        Object::String(s) => Object::Integer(s.len() as i64),
        Object::Array(arr) => Object::Integer(arr.len() as i64),
        obj => Object::Error(format!(
            "argument to `len` not supported, got {}",
            obj.object_type()
        )),
    }
}

fn builtin_puts(args: &[Object]) -> Object {
    for arg in args {
        println!("{}", arg.inspect());
    }
    Object::Null
}

fn builtin_first(args: &[Object]) -> Object {
    if args.len() != 1 {
        return Object::Error(format!(
            "wrong number of arguments. got={}, want=1",
            args.len()
        ));
    }

    match &args[0] {
        Object::Array(arr) => {
            if arr.is_empty() {
                Object::Null
            } else {
                arr[0].clone()
            }
        }
        obj => Object::Error(format!(
            "argument to `first` must be ARRAY, got {}",
            obj.object_type()
        )),
    }
}

fn builtin_last(args: &[Object]) -> Object {
    if args.len() != 1 {
        return Object::Error(format!(
            "wrong number of arguments. got={}, want=1",
            args.len()
        ));
    }

    match &args[0] {
        Object::Array(arr) => {
            if arr.is_empty() {
                Object::Null
            } else {
                arr[arr.len() - 1].clone()
            }
        }
        obj => Object::Error(format!(
            "argument to `last` must be ARRAY, got {}",
            obj.object_type()
        )),
    }
}

fn builtin_rest(args: &[Object]) -> Object {
    if args.len() != 1 {
        return Object::Error(format!(
            "wrong number of arguments. got={}, want=1",
            args.len()
        ));
    }

    match &args[0] {
        Object::Array(arr) => {
            if arr.is_empty() {
                Object::Null
            } else {
                Object::Array(arr[1..].to_vec())
            }
        }
        obj => Object::Error(format!(
            "argument to `rest` must be ARRAY, got {}",
            obj.object_type()
        )),
    }
}

fn builtin_push(args: &[Object]) -> Object {
    if args.len() != 2 {
        return Object::Error(format!(
            "wrong number of arguments. got={}, want=2",
            args.len()
        ));
    }

    match &args[0] {
        Object::Array(arr) => {
            let mut new_arr = arr.clone();
            new_arr.push(args[1].clone());
            Object::Array(new_arr)
        }
        obj => Object::Error(format!(
            "argument to `push` must be ARRAY, got {}",
            obj.object_type()
        )),
    }
}
