//! Running a plug-in: blocks natively, code in the sandbox.

use std::fmt;

use crate::{
    colour::nearest,
    message::check_message,
    model::{Blocks, Body, Dark, LightPlugin, Rgb, Slot},
    script::Script,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginError {
    /// Line of the script, when the error is in one.
    pub line: Option<usize>,
    pub message: String,
}

impl PluginError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            line: None,
            message: message.into(),
        }
    }
}

impl fmt::Display for PluginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "Line {line}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for PluginError {}

type Messages = Result<Vec<Vec<u8>>, PluginError>;

/// A plug-in ready to run; built once and reused.
pub struct Runner(Kind);

enum Kind {
    Blocks(Blocks),
    Script(Box<Script>),
}

impl Runner {
    pub fn new(p: &LightPlugin) -> Result<Self, PluginError> {
        Ok(Self(match &p.body {
            Body::Blocks(blocks) => Kind::Blocks(blocks.clone()),
            Body::Code { source, .. } => Kind::Script(Box::new(Script::new(source)?)),
        }))
    }

    /// The messages of the optional `fn start()`.
    pub fn start(&mut self) -> Messages {
        match &mut self.0 {
            Kind::Blocks(_) => Ok(vec![]),
            Kind::Script(script) => script.start(),
        }
    }

    pub fn light(&mut self, key: u8, colour: Rgb) -> Messages {
        match &mut self.0 {
            Kind::Blocks(blocks) => blocks_message(blocks, &blocks.light, key, Some(colour)),
            Kind::Script(script) => script.light(key, colour),
        }
    }

    pub fn dark(&mut self, key: u8) -> Messages {
        match &mut self.0 {
            Kind::Blocks(blocks) => {
                let slots = match &blocks.dark {
                    Dark::SameWithoutColour => &blocks.light,
                    Dark::Own(slots) => slots,
                };
                blocks_message(blocks, slots, key, None)
            }
            Kind::Script(script) => script.dark(key),
        }
    }

    /// The messages of the optional `fn stop()`.
    pub fn stop(&mut self) -> Messages {
        match &mut self.0 {
            Kind::Blocks(_) => Ok(vec![]),
            Kind::Script(script) => script.stop(),
        }
    }
}

/// The one message of a row of blocks; without a colour the key is dark.
fn blocks_message(blocks: &Blocks, slots: &[Slot], key: u8, colour: Option<Rgb>) -> Messages {
    let number = |c: Rgb| {
        let known: Vec<Rgb> = blocks.palette.iter().map(|p| p.colour).collect();
        blocks
            .palette
            .get(nearest(c, &known))
            .map_or(0, |p| p.number)
    };
    let bytes: Vec<u8> = slots
        .iter()
        .map(|&slot| match slot {
            Slot::Fixed(n) => n,
            Slot::Key => key,
            Slot::ColourNumber => colour.map_or(0, number),
            Slot::Red => colour.map_or(0, |c| c[0] / 2),
            Slot::Green => colour.map_or(0, |c| c[1] / 2),
            Slot::Blue => colour.map_or(0, |c| c[2] / 2),
        })
        .collect();
    check_message(&bytes).map_err(PluginError::new)?;
    Ok(vec![bytes])
}

/// Run every entry point once on a few keys and colours.
pub fn check(p: &LightPlugin) -> Result<(), PluginError> {
    const KEYS: [u8; 3] = [0, 60, 127];
    const COLOURS: [Rgb; 5] = [
        [255, 0, 0],
        [0, 255, 0],
        [0, 0, 255],
        [255, 255, 255],
        [0, 0, 0],
    ];
    let mut runner = Runner::new(p)?;
    runner.start()?;
    for key in KEYS {
        for colour in COLOURS {
            runner.light(key, colour)?;
        }
    }
    for key in KEYS {
        runner.dark(key)?;
    }
    runner.stop()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        codegen::to_code,
        model::{PaletteColour, Template},
    };

    fn plugin(body: Body) -> LightPlugin {
        LightPlugin {
            format: 1,
            id: "t".into(),
            name: "T".into(),
            keyboard: String::new(),
            body,
            rules: crate::default_rules(),
        }
    }

    fn code(source: &str) -> LightPlugin {
        plugin(Body::Code {
            source: source.into(),
            blocks: None,
        })
    }

    /// A script whose `light` has this body.
    fn light_body(body: &str) -> LightPlugin {
        code(&format!(
            "fn light(key, colour) {{\n{body}\n}}\nfn dark(key) {{}}\n"
        ))
    }

    fn run(body: &str) -> Messages {
        Runner::new(&light_body(body))?.light(60, [255, 0, 101])
    }

    fn error(body: &str) -> PluginError {
        run(body).unwrap_err()
    }

    #[test]
    fn blocks_send_the_same_bytes_as_their_code() {
        let mut palettes = vec![vec![], Template::SeveralColours.blocks().palette];
        palettes.push(vec![PaletteColour {
            number: 9,
            colour: [10, 20, 30],
        }]);
        palettes.push(
            (0..128)
                .map(|i| PaletteColour {
                    number: 127 - i,
                    colour: [i * 2, 255 - i, i],
                })
                .collect(),
        );
        let colours = [
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [255, 255, 255],
            [0, 0, 0],
            [123, 45, 201],
        ];
        let templates = [
            Template::SeveralColours,
            Template::OneColour,
            Template::AnyColour,
        ];
        for template in templates {
            for palette in &palettes {
                let mut blocks = template.blocks();
                blocks.palette = palette.clone();
                let script = to_code(&blocks);
                let mut native = Runner::new(&plugin(Body::Blocks(blocks))).unwrap();
                let mut scripted = Runner::new(&code(&script)).unwrap();
                assert_eq!(native.start(), scripted.start());
                for key in 0..128 {
                    for colour in colours {
                        let sent = native.light(key, colour);
                        assert!(sent.is_ok(), "{sent:?}");
                        assert_eq!(sent, scripted.light(key, colour), "{script}");
                    }
                    assert_eq!(native.dark(key), scripted.dark(key), "{script}");
                }
                assert_eq!(native.stop(), scripted.stop());
            }
        }
    }

    #[test]
    fn colour_and_nearest_are_available() {
        assert_eq!(
            run("send([240, colour.red / 2, colour.green, colour.blue, 247]);"),
            Ok(vec![vec![240, 127, 0, 101, 247]])
        );
        assert_eq!(
            run(r##"send([144, key, nearest(colour, ["#000000", "#ff0060"])]);"##),
            Ok(vec![vec![144, 60, 1]])
        );
        for bad in [r#""red""#, r##""#FFF""##, r##""#GG0000""##, "5"] {
            let e = error(&format!("nearest(colour, [{bad}]);"));
            assert!(e.message.contains("#RRGGBB"), "{e}");
            assert_eq!(e.line, Some(2));
        }
    }

    #[test]
    fn start_and_stop_are_optional_and_helpers_work() {
        let mut r = Runner::new(&code(
            "fn hello(n) { send([192, n]); }\n\
             fn start() { hello(1); }\n\
             fn light(key, colour) { for i in 0..2 { hello(i); } }\n\
             fn dark(key) {}\n",
        ))
        .unwrap();
        assert_eq!(r.start(), Ok(vec![vec![192, 1]]));
        assert_eq!(r.light(1, [0; 3]), Ok(vec![vec![192, 0], vec![192, 1]]));
        assert_eq!(r.dark(1), Ok(vec![]));
        assert_eq!(r.stop(), Ok(vec![]));
    }

    #[test]
    fn missing_entry_points() {
        let e = check(&code("fn dark(key) {}")).unwrap_err();
        assert_eq!(e.message, "The code needs a fn light(key, colour)");
        let e = check(&code("fn light(key) {}\nfn dark(key) {}")).unwrap_err();
        assert_eq!(e.message, "The code needs a fn light(key, colour)");
        let e = check(&code("fn light(key, colour) {}")).unwrap_err();
        assert_eq!(e.message, "The code needs a fn dark(key)");
    }

    #[test]
    fn unknown_functions_suggest_a_close_name() {
        let e = error("sned([144, key, 0]);");
        assert_eq!(
            e.to_string(),
            "Line 2: “sned” does not exist. Did you mean “send”?"
        );
        let e = error("nearst(colour, []);");
        assert!(e.message.ends_with("Did you mean “nearest”?"), "{e}");
        assert_eq!(
            error("open_file(\"x\");").message,
            "“open_file” does not exist."
        );
        let e = Runner::new(&code(
            "fn paint(k) {}\nfn light(key, colour) {\n  pant(key);\n}\nfn dark(key) {}",
        ))
        .unwrap()
        .light(1, [0; 3])
        .unwrap_err();
        assert_eq!(
            e.to_string(),
            "Line 3: “pant” does not exist. Did you mean “paint”?"
        );
        assert!(!error("send(5);").message.contains("does not exist"));
    }

    #[test]
    fn errors_inside_called_functions_keep_their_own_line() {
        let e = Runner::new(&code(
            "fn a() {\n  b();\n}\nfn b() {\n  send([1]);\n}\n\
             fn light(key, colour) {\n  a();\n}\nfn dark(key) {}",
        ))
        .unwrap()
        .light(1, [0; 3])
        .unwrap_err();
        assert_eq!(e.line, Some(5), "{e}");
        assert_eq!(e.message, "A message starts with a number from 128 to 240");
    }

    #[test]
    fn syntax_errors_have_a_line() {
        let e = Runner::new(&code("fn light(key, colour) {\n  let = 3;\n}"))
            .err()
            .unwrap();
        assert_eq!(e.line, Some(2), "{e}");
    }

    #[test]
    fn endless_loops_are_stopped() {
        for body in ["loop {}", "while true { let x = 1; }"] {
            assert_eq!(
                error(body).message,
                "This takes too long. Is there a loop that never ends?"
            );
        }
        // Each call starts from zero.
        let mut r = Runner::new(&light_body("for i in 0..1000 { let x = i; }")).unwrap();
        for _ in 0..50 {
            assert_eq!(r.light(1, [0; 3]), Ok(vec![]));
        }
    }

    #[test]
    fn deep_recursion_and_huge_data_are_stopped() {
        let e = check(&code(
            "fn down(n) { down(n + 1); }\nfn light(key, colour) { down(0); }\nfn dark(key) {}",
        ))
        .unwrap_err();
        assert_eq!(e.message, "A function calls itself too many times");
        for body in [
            "let a = [0]; loop { a += a; }",
            "let a = []; a.pad(100000, 0);",
            "let s = \"xxxxxxxx\"; loop { s += s; }",
            "let a = []; loop { a.push([0, 1, 2, 3, 4, 5, 6, 7]); }",
        ] {
            assert_eq!(
                error(body).message,
                "This makes a list or a text that is too big",
                "{body}"
            );
        }
        let deep = format!("let x = {}1{};", "(".repeat(200), " + 1)".repeat(200));
        assert!(run(&deep).is_err());
    }

    #[test]
    fn curry_is_disabled() {
        for body in [
            r#"let f = Fn("dark"); loop { f = f.curry(f); }"#,
            r#"let a = []; a.pad(200, 0); let f = Fn("dark"); loop { f = f.curry(a); }"#,
            r#"let f = Fn("dark"); f = curry(f, 1);"#,
        ] {
            assert!(run(body).is_err(), "{body}");
        }
    }

    #[test]
    fn functions_cannot_capture_variables() {
        for body in [
            "let x = 1; let f = || x; f.call();",
            "let f = || 0; loop { let g = f; f = || g.call(); }",
        ] {
            assert!(run(body).is_err(), "{body}");
        }
        // Holding itself is harmless: the function has no hold on `x`.
        assert_eq!(run("let x = 0; let f = || x; x = f;"), Ok(vec![]));
        // Without captures they still work.
        assert_eq!(run("[1, 2].map(|n| n * 2);"), Ok(vec![]));
    }

    #[test]
    fn costly_scripts_end_quickly() {
        let big = "let a = []; a.pad(256, 0);";
        let args = vec!["a"; 20_000].join(",");
        let vars: String = (0..4000).map(|i| format!("let v{i} = a;")).collect();
        let long = "x".repeat(30_000);
        let bodies = [
            format!("{big} loop {{ nope({args}); }}"),
            format!("{big} {vars}"),
            format!("{big} loop {{ let b = a; }}"),
            format!("{big} loop {{ let b = a + a; }}"),
        ];
        let scripts = bodies.iter().map(|b| light_body(b)).chain([code(&format!(
            "fn {long}y() {{}}\nfn light(key, colour) {{ {long}(); }}\nfn dark(key) {{}}"
        ))]);
        for plugin in scripts {
            let mut runner = Runner::new(&plugin).unwrap();
            let start = std::time::Instant::now();
            assert!(runner.light(60, [255, 0, 101]).is_err());
            assert!(start.elapsed().as_millis() < 300, "{:?}", start.elapsed());
        }
    }

    #[test]
    fn many_variables_and_big_lists_are_refused() {
        let vars: String = (0..100).map(|i| format!("let v{i} = 0;")).collect();
        assert_eq!(error(&vars).message, "This makes too many variables");
        assert_eq!(
            error("let a = []; a.pad(257, 0);").message,
            "This makes a list or a text that is too big"
        );
    }

    #[test]
    fn nothing_outside_the_sandbox() {
        for body in [
            "eval(\"1\");",
            "import \"std\" as s;",
            "export x;",
            "print(\"hi\");",
            "debug(1);",
            "open_file(\"/etc/passwd\");",
            "sleep(10);",
            "timestamp();",
            "exit();",
        ] {
            assert!(run(body).is_err(), "{body}");
        }
    }

    #[test]
    fn sends_are_checked_and_limited() {
        for body in [
            "send([144, key]);",
            "send([144, key, 300]);",
            "send([144, key, -1]);",
            "send([144, key, \"a\"]);",
            "send([144, key, 1.5]);",
        ] {
            assert_eq!(error(body).line, Some(2), "{body}");
        }
        assert_eq!(run("for i in 0..16 { send([192, i]); }").unwrap().len(), 16);
        assert_eq!(
            error("for i in 0..17 { send([192, i]); }").message,
            "At most 16 messages each time"
        );
    }

    #[test]
    fn a_failed_call_leaves_nothing_behind() {
        let mut r = Runner::new(&light_body("send([192, 1]); if key == 1 { nope(); }")).unwrap();
        assert!(r.light(1, [0; 3]).is_err());
        assert_eq!(r.light(2, [0; 3]), Ok(vec![vec![192, 1]]));
    }

    #[test]
    fn check_runs_the_templates_and_finds_bad_messages() {
        for t in [
            Template::SeveralColours,
            Template::OneColour,
            Template::AnyColour,
        ] {
            assert_eq!(check(&plugin(Body::Blocks(t.blocks()))), Ok(()));
        }
        let mut blocks = Template::OneColour.blocks();
        blocks.dark = Dark::Own(vec![Slot::Fixed(5), Slot::Key]);
        let e = check(&plugin(Body::Blocks(blocks))).unwrap_err();
        assert_eq!(e.line, None);
        // Only one key and colour fail.
        let e = check(&light_body(
            "if key == 127 && colour.red == 0 && colour.blue == 255 { send([0]); }",
        ));
        assert!(e.is_err());
        let e = check(&code(
            "fn stop() { send([1]); }\nfn light(key, colour) {}\nfn dark(key) {}",
        ));
        assert!(e.is_err());
    }
}
