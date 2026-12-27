//! The Rhai sandbox: a script can call our functions and plain language, nothing else.

use std::{cell::RefCell, rc::Rc};

use rhai::{
    AST, Array, CallFnOptions, Dynamic, Engine, EvalAltResult, FuncArgs, Position, Scope,
    packages::{
        ArithmeticPackage, BasicArrayPackage, BasicIteratorPackage, BasicStringPackage,
        LogicPackage, MoreStringPackage, Package,
    },
};

use crate::{
    PluginError, check_message, colour::nearest, explain::explain, explain::parse_error, model::Rgb,
};

const MAX_MESSAGES: usize = 16;

type Messages = Result<Vec<Vec<u8>>, PluginError>;
type Outbox = Rc<RefCell<Vec<Vec<u8>>>>;

/// The `colour` a script gets.
#[derive(Clone)]
struct Colour(Rgb);

pub(crate) struct Script {
    engine: Engine,
    ast: AST,
    outbox: Outbox,
}

impl Script {
    pub(crate) fn new(source: &str) -> Result<Self, PluginError> {
        let outbox = Outbox::default();
        let engine = engine(outbox.clone());
        let ast = engine.compile(source).map_err(parse_error)?;
        let script = Self {
            engine,
            ast,
            outbox,
        };
        if !script.has_function("light", 2) {
            return Err(PluginError::new("The code needs a fn light(key, colour)"));
        }
        if !script.has_function("dark", 1) {
            return Err(PluginError::new("The code needs a fn dark(key)"));
        }
        Ok(script)
    }

    pub(crate) fn start(&mut self) -> Messages {
        self.optional("start")
    }

    pub(crate) fn light(&mut self, key: u8, colour: Rgb) -> Messages {
        self.call("light", (i64::from(key), Colour(colour)))
    }

    pub(crate) fn dark(&mut self, key: u8) -> Messages {
        self.call("dark", (i64::from(key),))
    }

    pub(crate) fn stop(&mut self) -> Messages {
        self.optional("stop")
    }

    fn has_function(&self, name: &str, params: usize) -> bool {
        self.ast
            .iter_functions()
            .any(|f| f.name == name && f.params.len() == params)
    }

    fn optional(&mut self, name: &str) -> Messages {
        if self.has_function(name, 0) {
            self.call(name, ())
        } else {
            Ok(vec![])
        }
    }

    fn call(&mut self, name: &str, args: impl FuncArgs) -> Messages {
        self.outbox.borrow_mut().clear();
        // Only the function runs, not the statements around it.
        let options = CallFnOptions::new().eval_ast(false);
        let _: Dynamic = self
            .engine
            .call_fn_with_options(options, &mut Scope::new(), &self.ast, name, args)
            .map_err(|e| {
                let own: Vec<&str> = self.ast.iter_functions().map(|f| f.name).collect();
                explain(*e, &own)
            })?;
        Ok(self.outbox.take())
    }
}

fn engine(outbox: Outbox) -> Engine {
    let mut engine = Engine::new_raw();
    // Not the language core package: it has `sleep` and `exit`.
    ArithmeticPackage::new().register_into_engine(&mut engine);
    LogicPackage::new().register_into_engine(&mut engine);
    BasicStringPackage::new().register_into_engine(&mut engine);
    MoreStringPackage::new().register_into_engine(&mut engine);
    BasicArrayPackage::new().register_into_engine(&mut engine);
    BasicIteratorPackage::new().register_into_engine(&mut engine);
    for symbol in ["eval", "import", "export", "print", "debug"] {
        engine.disable_symbol(symbol);
    }
    engine.set_max_operations(20_000);
    engine.set_max_call_levels(16);
    engine.set_max_array_size(1024);
    engine.set_max_string_size(4096);
    engine.set_max_map_size(64);
    engine.set_max_expr_depths(32, 32);

    engine
        .register_type_with_name::<Colour>("colour")
        .register_get("red", |c: &mut Colour| i64::from(c.0[0]))
        .register_get("green", |c: &mut Colour| i64::from(c.0[1]))
        .register_get("blue", |c: &mut Colour| i64::from(c.0[2]));
    engine.register_fn("send", move |message: Array| send(&outbox, message));
    engine.register_fn("nearest", nearest_colour);
    engine
}

fn refuse(message: impl Into<String>) -> Box<EvalAltResult> {
    EvalAltResult::ErrorRuntime(message.into().into(), Position::NONE).into()
}

fn send(outbox: &Outbox, message: Array) -> Result<(), Box<EvalAltResult>> {
    let bytes = message
        .iter()
        .map(|n| n.as_int().ok().and_then(|n| u8::try_from(n).ok()))
        .collect::<Option<Vec<u8>>>()
        .ok_or_else(|| refuse("A message holds whole numbers from 0 to 255"))?;
    check_message(&bytes).map_err(refuse)?;
    let mut outbox = outbox.borrow_mut();
    if outbox.len() >= MAX_MESSAGES {
        return Err(refuse("At most 16 messages each time"));
    }
    outbox.push(bytes);
    Ok(())
}

fn nearest_colour(colour: Colour, known: Array) -> Result<i64, Box<EvalAltResult>> {
    let known = known
        .into_iter()
        .map(|c| c.into_string().ok().and_then(|text| parse_colour(&text)))
        .collect::<Option<Vec<Rgb>>>()
        .ok_or_else(|| refuse("nearest takes colours written like \"#RRGGBB\""))?;
    Ok(nearest(colour.0, &known) as i64)
}

fn parse_colour(text: &str) -> Option<Rgb> {
    let hex = text.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    let [_, r, g, b] = value.to_be_bytes();
    Some([r, g, b])
}
