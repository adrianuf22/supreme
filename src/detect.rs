//! Guesses a language from text alone, for buffers whose file name and first
//! line don't decide it. Rules are weighted regexes per language, built in
//! (`detect_default.toml`) and from the user's `detect.toml`.

use regex::Regex;
use serde::Deserialize;

use crate::config;

pub const DEFAULT_RULES: &str = include_str!("detect_default.toml");
/// Only this much text is scanned.
const SCAN_BYTES: usize = 20_000;
/// Fewer non-empty lines than this are never guessed.
const MIN_LINES: usize = 3;
/// JSON is checked by parsing, up to this size.
const JSON_MAX_BYTES: usize = 2 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    min_score: Option<i32>,
    margin: Option<f32>,
    #[serde(default)]
    rule: Vec<RuleSpec>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleSpec {
    language: String,
    #[serde(default)]
    extend: bool,
    patterns: Vec<PatternSpec>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PatternSpec {
    re: Option<String>,
    check: Option<String>,
    w: i32,
}

enum Matcher {
    Re(Regex),
    Json,
}

struct Pattern {
    matcher: Matcher,
    weight: i32,
}

struct Rule {
    language: String,
    patterns: Vec<Pattern>,
}

pub struct Detector {
    rules: Vec<Rule>,
    min_score: i32,
    margin: f32,
}

#[derive(Debug, PartialEq)]
pub struct Guess {
    pub language: String,
    pub score: i32,
    pub runner_up: i32,
}

impl Detector {
    /// Built-in rules, then the user's (`user` is detect.toml's text).
    /// `resolve` turns a written language name into a known one.
    /// Problems are returned, and the rule or pattern skipped.
    pub fn new(user: Option<&str>, resolve: &dyn Fn(&str) -> Option<String>) -> (Self, Vec<String>) {
        let mut errors = Vec::new();
        let mut d = Self { rules: Vec::new(), min_score: 6, margin: 1.5 };
        d.add("built-in detect rules", DEFAULT_RULES, resolve, &mut errors);
        if let Some(text) = user {
            d.add(config::DETECT, text, resolve, &mut errors);
        }
        (d, errors)
    }

    fn add(&mut self, name: &str, text: &str, resolve: &dyn Fn(&str) -> Option<String>, errors: &mut Vec<String>) {
        let file: File = match config::parse(name, text) {
            Ok(f) => f,
            Err(e) => return errors.push(e),
        };
        if let Some(s) = file.min_score {
            self.min_score = s;
        }
        if let Some(m) = file.margin {
            self.margin = m.max(1.0);
        }
        for spec in file.rule {
            let Some(language) = resolve(&spec.language) else {
                errors.push(format!("{name}: unknown language \"{}\"", spec.language));
                continue;
            };
            let mut patterns = Vec::new();
            for p in spec.patterns {
                let matcher = match (p.re, p.check.as_deref()) {
                    (Some(re), None) => match Regex::new(&re) {
                        Ok(r) => Matcher::Re(r),
                        Err(e) => {
                            let first = e.to_string().lines().last().unwrap_or("").trim().to_owned();
                            errors.push(format!("{name}: {language}: bad pattern '{re}': {first}"));
                            continue;
                        }
                    },
                    (None, Some("json")) => Matcher::Json,
                    _ => {
                        errors.push(format!("{name}: {language}: each pattern needs re = '...' or check = \"json\""));
                        continue;
                    }
                };
                patterns.push(Pattern { matcher, weight: p.w });
            }
            match self.rules.iter_mut().find(|r| r.language == language) {
                Some(r) if spec.extend => r.patterns.extend(patterns),
                Some(r) => r.patterns = patterns,
                None => self.rules.push(Rule { language, patterns }),
            }
        }
    }

    pub fn guess(&self, text: &str) -> Option<Guess> {
        let mut end = text.len().min(SCAN_BYTES);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let sample = &text[..end];
        if sample.lines().filter(|l| !l.trim().is_empty()).take(MIN_LINES).count() < MIN_LINES {
            return None;
        }
        let mut scores: Vec<(i32, &str)> = self
            .rules
            .iter()
            .map(|rule| {
                let score = rule
                    .patterns
                    .iter()
                    .filter(|p| match &p.matcher {
                        Matcher::Re(re) => re.is_match(sample),
                        Matcher::Json => is_json(text),
                    })
                    .map(|p| p.weight)
                    .sum();
                (score, rule.language.as_str())
            })
            .collect();
        scores.sort_by(|a, b| b.0.cmp(&a.0));
        let (top, language) = *scores.first()?;
        let runner_up = scores.get(1).map_or(0, |s| s.0);
        let clear = top >= self.min_score && top as f32 >= self.margin * runner_up.max(0) as f32 && top > runner_up;
        clear.then(|| Guess { language: language.to_owned(), score: top, runner_up })
    }
}

fn is_json(text: &str) -> bool {
    let t = text.trim_start();
    (t.starts_with('{') || t.starts_with('['))
        && text.len() <= JSON_MAX_BYTES
        && serde_json::from_str::<serde::de::IgnoredAny>(text).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::highlight::Syntaxes;

    fn detector() -> Detector {
        let s = Syntaxes::load_default();
        let (d, errors) = Detector::new(None, &|n| s.resolve_name(n));
        assert!(errors.is_empty(), "{errors:?}");
        d
    }

    /// Real-looking snippets with no file name and no telling first line.
    const CORPUS: &[(&str, &str)] = &[
        ("PHP", "class UserController extends Controller {\n    public function show($id) {\n        $user = User::find($id);\n        return view('user', ['user' => $user]);\n    }\n}\n"),
        ("PHP", "$items = [1, 2, 3];\nforeach ($items as $item) {\n    echo $item * 2;\n}\n$this->total = count($items);\n"),
        ("JavaScript", "const users = await fetch('/api/users').then(r => r.json());\nfor (const u of users) {\n  console.log(u.name);\n}\ndocument.title = `${users.length} users`;\n"),
        ("JavaScript", "const express = require('express');\nconst app = express();\napp.get('/', function (req, res) {\n  res.send('ok');\n});\nmodule.exports = app;\n"),
        ("TypeScript", "interface User {\n  id: number;\n  name: string;\n}\nexport function greet(user: User): string {\n  return `Sup, ${user.name}`;\n}\n"),
        ("TypeScript", "type Props = { title: string; count?: number };\nconst total: number = items.length;\nexport class Store {\n  private items: string[] = [];\n}\n"),
        ("Python", "from pathlib import Path\n\ndef count_lines(path):\n    with open(path) as f:\n        return sum(1 for _ in f)\n\nfor p in Path('.').glob('*.py'):\n    print(p, count_lines(p))\n"),
        ("Python", "class Stack:\n    def __init__(self):\n        self.items = []\n\n    def push(self, x):\n        self.items.append(x)\n"),
        ("Rust", "use std::fs;\n\nfn main() {\n    let mut total = 0;\n    for entry in fs::read_dir(\".\").unwrap() {\n        total += 1;\n    }\n    println!(\"{total} files\");\n}\n"),
        ("Rust", "#[derive(Debug, Clone)]\npub struct Point {\n    x: f64,\n    y: f64,\n}\nimpl Point {\n    pub fn norm(&self) -> f64 { (self.x * self.x + self.y * self.y).sqrt() }\n}\n"),
        ("Go", "package main\n\nimport (\n\t\"fmt\"\n\t\"os\"\n)\n\nfunc main() {\n\tdata, err := os.ReadFile(\"x\")\n\tif err != nil {\n\t\tpanic(err)\n\t}\n\tfmt.Println(len(data))\n}\n"),
        ("Java", "package com.example;\n\nimport java.util.List;\n\npublic class Main {\n    public static void main(String[] args) {\n        System.out.println(\"Sup?!\");\n    }\n}\n"),
        ("C#", "using System;\nusing System.Linq;\n\nnamespace Demo\n{\n    public class Person\n    {\n        public string Name { get; set; }\n    }\n}\n"),
        ("C", "#include <stdio.h>\n#include <stdlib.h>\n\nint main(void) {\n    char *buf = malloc(64);\n    printf(\"%s\\n\", buf);\n    free(buf);\n    return 0;\n}\n"),
        ("C++", "#include <iostream>\n#include <vector>\n\nint main() {\n    std::vector<int> v{1, 2, 3};\n    for (auto x : v) std::cout << x << std::endl;\n    return 0;\n}\n"),
        ("Ruby", "require 'json'\n\nclass Greeter < Base\n  attr_reader :name\n\n  def greet\n    puts \"Sup, #{name}\"\n  end\nend\n"),
        ("Lua", "local M = {}\n\nlocal function add(a, b)\n  return a + b\nend\n\nfor i, v in ipairs({1, 2, 3}) do\n  if v ~= 2 then\n    print(add(i, v))\n  end\nend\n\nreturn M\n"),
        ("HTML", "<html>\n<head><title>Sup</title></head>\n<body>\n  <div class=\"box\"><p>Hello</p></div>\n</body>\n</html>\n"),
        ("XML", "<project xmlns=\"http://maven.apache.org/POM/4.0.0\">\n  <modelVersion>4.0.0</modelVersion>\n  <artifactId>demo</artifactId>\n</project>\n"),
        ("CSS", "body {\n  margin: 0;\n  font-family: system-ui;\n}\n.box > p {\n  color: #333;\n  padding: 12px;\n}\n@media (max-width: 600px) {\n  .box { display: none; }\n}\n"),
        ("JSON", "{\n  \"name\": \"supreme\",\n  \"version\": \"0.1.0-beta.1\",\n  \"tags\": [\"editor\", \"rust\"]\n}\n"),
        ("YAML", "name: CI\non:\n  push:\n    branches: [master]\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: cargo test\n"),
        ("TOML", "[package]\nname = \"supreme\"\nversion = \"0.1.0\"\n\n[dependencies]\neframe = \"0.31\"\n"),
        ("SQL", "SELECT u.name, COUNT(o.id) AS orders\nFROM users u\nLEFT JOIN orders o ON o.user_id = u.id\nWHERE u.active = 1\nGROUP BY u.name;\n"),
        ("SQL", "CREATE TABLE users (\n  id INT PRIMARY KEY,\n  name VARCHAR(80) NOT NULL\n);\nINSERT INTO users VALUES (1, 'Ana');\n"),
        ("Bourne Again Shell (bash)", "set -euo pipefail\nfor f in *.log; do\n  if [ -s \"$f\" ]; then\n    echo \"$f\"\n  fi\ndone\nexport PATH=\"$HOME/bin:$PATH\"\n"),
        ("Markdown", "# Supreme\n\nMy own **text editor**.\n\n## Install\n\n```bash\ncargo run\n```\n\nSee [the docs](https://example.com).\n"),
        ("Dockerfile", "FROM rust:1.84 AS build\nWORKDIR /app\nCOPY . .\nRUN cargo build --release\nCMD [\"./target/release/supreme\"]\n"),
    ];

    #[test]
    fn guesses_the_corpus() {
        let d = detector();
        let mut wrong = Vec::new();
        for (want, text) in CORPUS {
            let got = d.guess(text).map(|g| g.language);
            if got.as_deref() != Some(*want) {
                wrong.push(format!("{want}: got {got:?}\n{text}"));
            }
        }
        assert!(wrong.is_empty(), "{} of {} wrong:\n\n{}", wrong.len(), CORPUS.len(), wrong.join("\n"));
    }

    #[test]
    fn stays_quiet_when_unsure() {
        let d = detector();
        assert_eq!(d.guess("x = 1"), None, "too short");
        assert_eq!(d.guess("Dear Ana,\n\nthanks for the coffee yesterday.\nSee you soon,\nRafael\n"), None, "prose");
        assert_eq!(d.guess(""), None);
    }

    #[test]
    fn user_rules_replace_extend_or_disable() {
        let s = Syntaxes::load_default();
        let resolve = |n: &str| s.resolve_name(n);
        let lua = "local x = 1\nlocal function f()\nend\n";
        let (d, e) = Detector::new(None, &resolve);
        assert!(e.is_empty());
        assert_eq!(d.guess(lua).unwrap().language, "Lua");

        let (d, e) = Detector::new(Some("[[rule]]\nlanguage = \"lua\"\npatterns = []\n"), &resolve);
        assert!(e.is_empty(), "{e:?}");
        assert_eq!(d.guess(lua), None, "disabled");

        let user = "[[rule]]\nlanguage = \"Rust\"\nextend = true\npatterns = [{ re = '(?m)^local ', w = 20 }]\n";
        let (d, e) = Detector::new(Some(user), &resolve);
        assert!(e.is_empty(), "{e:?}");
        assert_eq!(d.guess(lua).unwrap().language, "Rust", "extended rule wins");
    }

    #[test]
    fn bad_user_rules_are_reported_not_fatal() {
        let s = Syntaxes::load_default();
        let user = "[[rule]]\nlanguage = \"Klingon\"\npatterns = []\n\n[[rule]]\nlanguage = \"PHP\"\nextend = true\npatterns = [{ re = '(unclosed', w = 1 }, { w = 2 }]\n";
        let (d, e) = Detector::new(Some(user), &|n| s.resolve_name(n));
        assert_eq!(e.len(), 3, "{e:?}");
        assert!(e[0].contains("Klingon"));
        assert!(d.guess("<?php\necho 1;\necho 2;\n").is_some(), "built-ins still work");
        let (_, e) = Detector::new(Some("min_score = [\n"), &|n| s.resolve_name(n));
        assert!(e[0].starts_with("detect.toml"), "{e:?}");
    }
}
