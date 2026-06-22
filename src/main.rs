use std::{env,
 io::Read};
use std::fs::File;

use anyhow::{Result,
 bail};

enum TokenType {
  // Single-character tokens
  LeftParen, RightParen, LeftBrace, RightBrace,
  Comma, Dot, Minus, Plus, Semicolon, Slash, Star,

  // OneOrTwoCharacterTokens
  Bang, BangEqual, Equal, EqualEqual, Greater, GreaterEqual, Less, LessEqual,

  // Literals
  Identifier, String, Number,

  // Keywords
  And, Class, Else, False, Fun, For, If, Nil, Or,
  Print, Return, Super, This, True, Var, While,

  Eof
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    match args.as_slice() {
        [] => run_prompt(),

        [script] => run_script(script.as_str())?,

        _ => bail!("Usage: mypl [script]"),

    };

    Ok(())
}

fn run_prompt() {}

fn run_script(script: &str) -> Result<()> {
  let mut script = File::open(script)?;
  let mut contents = String::new();
  script.read_to_string(&mut contents)?;
  Ok(run(contents))
}

fn run(script: String) {
    Scanner scanner = new Scanner(source);
    Vec<Token> tokens = scanner.scanTokens();

    // For now,
 just print the tokens.
    for (Token token : tokens) {
      System.out.println(token);
    }
  }
