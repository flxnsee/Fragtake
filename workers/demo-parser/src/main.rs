use serde::Serialize;
use source2_demo::prelude::*;
use std::{
    env,
    fs::File,
    io::{self, BufReader, Read, Seek},
    process::ExitCode,
};

#[derive(Default, Serialize)]
struct Index {
    round_starts: Vec<u32>,
    deaths: Vec<Death>,
}

#[derive(Serialize)]
struct Death {
    tick: u32,
    attacker: Option<i32>,
    victim: Option<i32>,
    headshot: Option<bool>,
}

#[observer]
#[uses_game_events]
impl Index {
    #[on_game_event]
    fn event(&mut self, ctx: &Context, ge: &GameEvent) -> ObserverResult {
        match ge.name() {
            "round_start" => self.round_starts.push(ctx.tick()),
            "player_death" => self.deaths.push(Death {
                tick: ctx.tick(),
                attacker: ge
                    .get_value("attacker")
                    .ok()
                    .and_then(|v| v.try_into().ok()),
                victim: ge.get_value("userid").ok().and_then(|v| v.try_into().ok()),
                headshot: ge
                    .get_value("headshot")
                    .ok()
                    .and_then(|v| v.try_into().ok()),
            }),
            _ => {}
        }
        Ok(())
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let path = args
        .next()
        .filter(|_| args.next().is_none())
        .ok_or("Usage: fragtake-demo <match.dem>")?;
    let mut file = File::open(path)?;
    if file.metadata()?.len() < 16 {
        return Err("Incomplete Source 2 header".into());
    }
    let mut magic = [0; 8];
    file.read_exact(&mut magic)?;
    if &magic != b"PBDEMS2\0" {
        return Err("Expected a Source 2 demo".into());
    }
    file.rewind()?;
    let mut parser = Parser::from_reader(BufReader::new(file))?;
    let index = parser.register_observer::<Index>();
    parser.run_to_end()?;
    serde_json::to_writer(io::stdout().lock(), &*index.borrow())?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
