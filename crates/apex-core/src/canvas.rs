use crate::script::Value;
use std::sync::Mutex;

struct CanvasContext {
    event: Vec<Value>,
    width: i64,
    height: i64,
}

static CONTEXT: Mutex<CanvasContext> = Mutex::new(CanvasContext {
    event: Vec::new(),
    width: 0,
    height: 0,
});

pub fn publish_event(event: Vec<Value>, width: i64, height: i64) {
    let mut context = CONTEXT.lock().unwrap_or_else(|error| error.into_inner());
    context.event = event;
    context.width = width;
    context.height = height;
}

pub fn reset() {
    let mut context = CONTEXT.lock().unwrap_or_else(|error| error.into_inner());
    context.event.clear();
    context.width = 0;
    context.height = 0;
}

pub fn event() -> Value {
    let context = CONTEXT.lock().unwrap_or_else(|error| error.into_inner());
    Value::List(context.event.clone())
}

pub fn size() -> Value {
    let context = CONTEXT.lock().unwrap_or_else(|error| error.into_inner());
    Value::List(vec![Value::Int(context.width), Value::Int(context.height)])
}
