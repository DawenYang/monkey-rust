use crate::{
    ast::{Expression, Statement},
    object::{Environment, Function, Object, ObjectType},
    token::TRUE,
};

const UNKNOWN_OPERATOR_ERROR: &str = "unknown operator";
const TYPE_MISMATCH_ERROR: &str = "type mismatch";
const IDENTIFIER_NOT_FOUND_ERROR: &str = "identifier not found";
const NOT_FUNCTION_ERROR: &str = "not a function";

pub fn eval(node: &Statement, env: &mut Environment) -> Object {
    todo!("")
}

fn eval_expressions(exps: &[Expression], env: &mut Environment) -> Vec<Object> {
    let mut result = Vec::new();

    // for exp in exps {
    //     let evaluated =
    // }

    result
}

fn apply_function(func: Object, args: Vec<Object>) -> Object {
    todo!("");
    // match func {
    //     Object::Function(function) => {
    //         let mut extended_env = extend_function_env(&function, args);
    //     }
    // }
}

fn extend_function_env(func: &Function, args: Vec<Object>) -> Environment {
    let mut env = Environment::new_enclosed(func.env.clone());

    for (param_idx, param) in func.parameters.iter().enumerate() {
        env.set(param.value.clone(), args[param_idx].clone());
    }

    env
}

fn unwrap_return_value(obj: Object) -> Object {
    match obj {
        Object::ReturnValue(val) => *val,
        _ => obj,
    }
}

fn is_truthy(obj: &Object) -> bool {
    match obj {
        Object::Null => false,
        Object::Boolean(true) => true,
        Object::Boolean(false) => false,
        _ => true,
    }
}

fn native_bool_to_boolean_object(input: bool) -> Object {
    if input {
        Object::Boolean(true)
    } else {
        Object::Boolean(false)
    }
}

fn new_error(message: &str) -> Object {
    Object::Error(message.to_string())
}

fn is_error(obj: &Object) -> bool {
    matches!(obj.object_type(), ObjectType::Error)
}
