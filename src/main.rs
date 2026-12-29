//! Local command line and protocol v1. No model or network required.
use rusty_titan::{MAX_BYTES, Program, STEPS};
use serde::Deserialize;
use serde_json::{Value, json};
use std::fs::File;
use std::io::{self, BufRead, Read, Write};
use std::process::ExitCode;

const USAGE: &str = "titan check|run|inspect|serve FILE  or  titan compare BASE CANDIDATE";
const FRAME: u64 = 400 * 1024;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
enum Request {
    Run {
        id: u64,
    },
    Inspect {
        id: u64,
    },
    Why {
        id: u64,
        name: String,
        step: usize,
    },
    Try {
        id: u64,
        base: String,
        source: String,
    },
}

fn error(code: &str, message: impl ToString) -> Value {
    json!({"code":code,"message":message.to_string()})
}

fn response(id: Option<u64>, program: Option<&Program>, result: Result<Value, Value>) -> Value {
    let mut reply =
        json!({"v":1,"id":id,"base":program.map(Program::revision),"ok":result.is_ok()});
    match result {
        Ok(data) => reply["result"] = data,
        Err(err) => reply["error"] = err,
    }
    reply
}

fn compare(program: &Program, source: &str) -> Result<Value, Value> {
    program
        .trial(source)
        .map(|trial| json!(trial))
        .map_err(|err| json!(err))
}

fn handle(program: &Program, frame: &[u8]) -> Value {
    let (id, result) = match serde_json::from_slice(frame) {
        Ok(Request::Run { id }) => (id, Ok(json!(program.output()))),
        Ok(Request::Inspect { id }) => (id, Ok(program.inspect())),
        Ok(Request::Why { id, name, step }) => (id, program.why(&name, step).map_err(|e| json!(e))),
        Ok(Request::Try { id, base, source }) => (
            id,
            if base == program.revision() {
                compare(program, &source)
            } else {
                Err(error(
                    "stale",
                    "expected the session base digest from run or inspect",
                ))
            },
        ),
        Err(e) => return response(None, Some(program), Err(error("request", e))),
    };
    response(Some(id), Some(program), result)
}

fn serve(program: &Program, mut input: impl BufRead, out: &mut impl Write) -> io::Result<()> {
    let mut frame = Vec::new();
    loop {
        frame.clear();
        let n = input
            .by_ref()
            .take(FRAME + 1)
            .read_until(b'\n', &mut frame)?;
        if n == 0 {
            return Ok(());
        }
        let reply = if n as u64 > FRAME {
            // Drain without buffering the rest, preserving the next request.
            if !frame.ends_with(b"\n") {
                input.skip_until(b'\n')?;
            }
            response(
                None,
                Some(program),
                Err(error("frame", "request exceeds 400 KiB")),
            )
        } else {
            handle(program, &frame)
        };
        writeln!(out, "{reply}")?;
        out.flush()?;
    }
}

fn load(path: &str) -> Result<String, Value> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| error("io", format!("{path}: {e}")))?;
    if bytes.len() > MAX_BYTES {
        return Err(
            json!({"code":"size","message":"source exceeds 65536 bytes","span":null,"step":null}),
        );
    }
    String::from_utf8(bytes).map_err(|e| error("io", format!("{path}: {e}")))
}

fn execute(args: &[String], out: &mut impl Write) -> io::Result<bool> {
    let command = args.first().map(String::as_str);
    let valid = match command {
        Some("compare") => args.len() == 3,
        Some("check" | "inspect" | "run" | "serve") => args.len() == 2,
        _ => false,
    };
    if !valid {
        writeln!(out, "{}", response(None, None, Err(error("usage", USAGE))))?;
        return Ok(false);
    }
    let program =
        match load(&args[1]).and_then(|text| Program::compile(&text).map_err(|e| json!(e))) {
            Ok(p) => p,
            Err(e) => {
                writeln!(out, "{}", response(None, None, Err(e)))?;
                return Ok(false);
            }
        };
    let result = match command {
        Some("run") => Ok(json!(program.output())),
        Some("inspect") => Ok(program.inspect()),
        Some("compare") => load(&args[2]).and_then(|text| compare(&program, &text)),
        Some("serve") => return serve(&program, io::stdin().lock(), out).map(|()| true),
        _ => Ok(json!({"definitions":program.definitions(),"steps":STEPS})),
    };
    let ok = result.is_ok();
    writeln!(out, "{}", response(None, Some(&program), result))?;
    Ok(ok)
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|s| s.into_string())
        .collect::<Result<Vec<_>, _>>();
    let Ok(args) = args else {
        let reply = response(None, None, Err(error("usage", "arguments must be UTF-8")));
        let _ = writeln!(io::stdout().lock(), "{reply}");
        return ExitCode::FAILURE;
    };
    match execute(&args, &mut io::stdout().lock()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("stdout or stdin failed: {e}");
            ExitCode::FAILURE
        }
    }
}
