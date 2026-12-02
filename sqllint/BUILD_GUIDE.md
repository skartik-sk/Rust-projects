# sqllint — Build Guide

A step-by-step guide to building `sqllint`, a SQL lint/format CLI in Rust.
You write all the code; this file tells you what to build, in what order,
and the traps to avoid. No code files are included — only shapes, rules,
and algorithms.

---

## 1. What you're building

A CLI with **two commands**, both of which **edit `.sql` files in place**:

| Command | What it does |
|---|---|
| `sqllint upper <FILE>...` | Uppercases SQL keywords only. Your layout/whitespace is preserved byte-for-byte. |
| `sqllint format <FILE>...` | Full pretty-print: rebuilds layout (line breaks + indentation) AND uppercases keywords. |

Both accept a `--check` flag: report what *would* change, touch nothing.

Why this tool: you write queries in lowercase, but keywords read better in
UPPERCASE. So the machine fixes your habit for you.

### Example

Input (`queries.sql`):

```sql
select u.id, u.name, count(*) as cnt from users u
join orders o on o.user_id = u.id
where u.active = true and o.created_at > 'select me' -- and select here too
group by u.id, u.name order by cnt desc;
```

After `sqllint upper queries.sql` — same layout, only keywords change
(note the string literal and the comment are untouched):

```sql
SELECT u.id, u.name, COUNT(*) AS cnt FROM users u
JOIN orders o ON o.user_id = u.id
WHERE u.active = TRUE AND o.created_at > 'select me' -- and select here too
GROUP BY u.id, u.name ORDER BY cnt DESC;
```

After `sqllint format queries.sql`:

```sql
SELECT u.id, u.name, COUNT(*) AS cnt
FROM users u
JOIN orders o ON o.user_id = u.id
WHERE u.active = TRUE
    AND o.created_at > 'select me' -- and select here too
GROUP BY u.id, u.name
ORDER BY cnt DESC;
```

---

## 2. CLI contract (the spec — implement exactly this)

```
sqllint upper   <FILE>... [--check]
sqllint format  <FILE>... [--check]
```

- `<FILE>...` — one or more paths. Process each independently; keep going
  if one fails, report all failures at the end.
- Default behavior: **rewrite the file in place**.
- `--check` — dry-run. Print `would reformat: <path>` (or
  `already formatted: <path>`) per file. Never write.
- Quiet on success (like `rustfmt`). Errors go to stderr.

Exit codes:

| Code | Meaning |
|---|---|
| 0 | Success, or `--check` found nothing to change |
| 1 | `--check` found changes needed |
| 2 | Error (missing file, unreadable, invalid UTF-8, …) |

---

## 3. Setup

Your crate already exists as a workspace member. Add to `sqllint/Cargo.toml`:

```toml
[dependencies]
clap = { workspace = true, features = ["derive"] }
anyhow = { workspace = true }

[dev-dependencies]
tempfile = { workspace = true }
```

Nothing else. The whole point of this project is that **you own the SQL
engine** — no `sqlparser`, no `sqlformat`.

---

## 4. Project layout

Make it a lib + thin binary so the logic is testable without spawning a
process:

```
sqllint/
  Cargo.toml
  src/
    main.rs        # ~15 lines: parse args, call sqllint::run, set exit code
    lib.rs         # module declarations + pub fn run(cli) -> exit code
    cli.rs         # clap structs
    keywords.rs    # the SQL keyword list
    lexer.rs       # string -> Vec<Token>
    upper.rs       # casing pass: Vec<Token> -> Vec<Token>
    format.rs      # layout pass: Vec<Token> -> String
    io.rs          # read file, atomic in-place write
  tests/
    cli.rs         # end-to-end tests using tempfile
```

Data flow for both commands:

```
file ──read──▶ String ──lex──▶ Vec<Token> ──transform──▶ Vec<Token>/String ──write──▶ file
                                              │
                     upper:   map keywords to uppercase (keep whitespace tokens)
                     format:  drop whitespace, re-layout everything
```

---

## 5. The big idea: lex, transform, render

**Why not regex?** A naive `s/\bselect\b/SELECT/g` breaks on exactly the
things real SQL is full of:

- string literals: `where note = 'please select an option'`
- comments: `-- todo: select faster index`
- quoted identifiers: `"select"` is a column name, not a keyword

So step one is always a **lexer**: split the input into tokens that know
whether they're inside a string/comment/identifier. Only `Word` tokens that
match the keyword list get uppercased. Everything else passes through
untouched. This lexer is the heart of the project — everything else is
easy once it exists.

---

## 6. Module guide

### 6.1 `keywords.rs`

Two static lists:

1. `KEYWORDS` — everything you want uppercased. Start with ~100 core words:

   clause words: `SELECT FROM WHERE INSERT INTO VALUES UPDATE SET DELETE
   CREATE TABLE DROP ALTER ADD COLUMN JOIN INNER LEFT RIGHT FULL OUTER CROSS
   ON AS AND OR NOT IN IS NULL LIKE ILIKE BETWEEN EXISTS CASE WHEN THEN ELSE
   END GROUP BY HAVING LIMIT OFFSET UNION ALL DISTINCT INTERSECT EXCEPT WITH
   RECURSIVE RETURNING PRIMARY KEY FOREIGN REFERENCES UNIQUE DEFAULT CHECK
   CONSTRAINT INDEX VIEW IF ASC DESC TRUE FALSE UNKNOWN USING NATURAL LATERAL
   OVER PARTITION ROWS RANGE PRECEDING FOLLOWING CURRENT ROW UNBOUNDED WINDOW
   FILTER FETCH FIRST NEXT ONLY CONFLICT DO NOTHING EXCLUDED`

   types: `INT INTEGER SMALLINT BIGINT DECIMAL NUMERIC FLOAT REAL DOUBLE
   PRECISION CHAR VARCHAR TEXT BOOLEAN BOOL DATE TIME TIMESTAMP INTERVAL JSON
   JSONB UUID BLOB SERIAL`

   functions: `COUNT SUM AVG MIN MAX COALESCE NULLIF CAST TRIM EXTRACT
   POSITION CONCAT GREATEST LEAST`

   …extend as you hit gaps in real queries. Keep it sorted alphabetically
   so you can binary-search it (or build a `HashSet` once with
   `std::sync::LazyLock`).

2. `RESERVED` — the ~30 clause-level words the *formatter* treats
   specially (`SELECT FROM WHERE GROUP ORDER HAVING LIMIT OFFSET JOIN
   LEFT RIGHT FULL INNER OUTER CROSS ON USING AND OR UNION INTERSECT
   EXCEPT WITH VALUES SET RETURNING INSERT UPDATE DELETE CASE WHEN THEN
   ELSE END`). This set is about *layout*, not casing. Keep the two lists
   separate — `COUNT` must be uppercased but must NOT get a line break
   before it.

API shape: `pub fn is_keyword(word: &str) -> bool` — compare
case-insensitively (upper-case the candidate, then look it up).

### 6.2 `lexer.rs`

```rust
pub enum Token {
    Word(String),          // bare word: select, users, COUNT, cnt
    QuotedIdent(String),   // "ident"  `ident`  [ident]  — original text incl. quotes
    StringLiteral(String), // 'text' — original text incl. quotes
    Number(String),        // 42  3.14
    Operator(String),      // = <> <= >= != || ::
    Punct(char),           // ( ) , ; . *
    Whitespace(String),    // spaces, tabs, newlines — kept for exact round-trip
    Comment(String),       // -- line   /* block */ — original text incl. markers
}
```

Store **original text** in every variant so that joining tokens back
reproduces the input exactly.

Lexer loop: walk the input with a `peekable` iterator (or byte index).
Dispatch on the current character:

| Starts with | Token | Scan rule / trap |
|---|---|---|
| whitespace | `Whitespace` | Consume the whole run as one token |
| `'` | `StringLiteral` | Scan to closing `'`. **Trap:** `''` is an escaped quote, not the end — `it''s` is one literal |
| `"` or `` ` `` | `QuotedIdent` | Scan to the matching quote char (no escaping in v1) |
| `-` followed by `-` | `Comment` | To end of line, newline NOT included |
| `/*` | `Comment` | To the first `*/` (v1: not nested) |
| digit | `Number` | Digits plus at most one `.` |
| letter, `_`, `$` | `Word` | Consume `[A-Za-z0-9_$]*` |
| two-char op (`<> <= >= != || ::`) | `Operator` | Check two-char list **before** single-char, else `1<2` lexes wrong |
| anything else | `Punct` | Single char |

Write `pub fn lex(input: &str) -> Vec<Token>` and its partner
`pub fn render(tokens: &[Token]) -> String` (concatenate original texts).

**Property to test:** for *any* input, `render(lex(s)) == s`. This
round-trip invariant is the lexer's contract; test it on nasty inputs
(unterminated string, `a<=b`, `--`, `/* */ /* */`, empty input).

### 6.3 `upper.rs`

Trivial once the lexer exists:

1. `lex(input)`
2. For each token: if `Word(w)` and `is_keyword(w)` → `Word(w.to_uppercase())`.
   Everything else — including every `Whitespace` and `Comment` — passes
   through unchanged.
3. `render(tokens)`.

That's the whole pass. The correctness lives in the lexer, not here.

### 6.4 `format.rs`

A rebuild-from-scratch layouter. Pipeline:

1. `lex(input)`
2. **Drop** all `Whitespace` tokens (layout is being replaced).
3. Apply the same casing map as `upper` (factor that map into a shared
   helper so the two commands never disagree).
4. Run the layout state machine below over the remaining tokens.

### The layout rules (v1)

Indent: 4 spaces per level.

**Line-break rules** — before these tokens, emit a newline:

| Token | Newline behavior |
|---|---|
| major clauses (`SELECT FROM WHERE GROUP BY HAVING ORDER LIMIT OFFSET UNION INTERSECT EXCEPT VALUES SET RETURNING`) | newline, indent level 0 |
| `JOIN` words (`JOIN LEFT JOIN RIGHT JOIN …`) and `ON`, `USING` | newline, indent level 1 |
| `AND`, `OR` | newline, indent level 1 |
| `;` | stays at end of line; then a **blank** line before the next statement |
| everything else | no forced newline |

**Subquery parens** — lookahead rule: when you hit `(`, peek at the next
token; if it's the word `SELECT`, break inside the parens:

```
WHERE id IN (
    SELECT user_id FROM orders
)
```

Otherwise parens stay inline (function calls, `IN (...)` lists).
Track paren depth; each open subquery-paren adds an indent level, its
matching `)` removes one and gets a newline before it.

**Spacing rules** between adjacent tokens on the same line:

| Situation | Space? |
|---|---|
| around `.` (qualified names: `u.id`) | no |
| after `(` / before `)` | no |
| before `,` / before `;` | no |
| after `,` | one |
| before `(` | one **unless** previous token is a `Word` that is in `KEYWORDS` but **not** in `RESERVED` → then none. This gives `COUNT(*)` and `MAX(a)` no space, but `IN (1, 2)` keeps one |
| anything else (word word, word punct, …) | one |

**Comments:** keep a line comment attached to whatever precedes it on that
line (just render it after the next token's output with a single space);
block comments render inline. Comments are fiddly — if they fight you,
v1 may simply keep them on their own line. That's acceptable.

End output with exactly one trailing newline.

**Implementation shape:** a single loop over tokens carrying a small
state struct — `indent: usize`, `at_line_start: bool`,
`pending_space: bool`, `paren_indents: Vec<bool>` (which open-parens were
subquery parens). Decide per token: newline? spaces? then push the
token's text. No recursion needed for v1.

### 6.5 `cli.rs` + `lib.rs` + `main.rs`

Clap derive skeleton (this is config, not logic):

```rust
#[derive(Parser)]
#[command(name = "sqllint", version, about = "Format and lint SQL files")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Uppercase SQL keywords, preserving layout
    Upper {
        files: Vec<PathBuf>,
        #[arg(long)]
        check: bool,
    },
    /// Pretty-print SQL and uppercase keywords
    Format {
        files: Vec<PathBuf>,
        #[arg(long)]
        check: bool,
    },
}
```

- `lib.rs`: `pub fn run(cli: Cli) -> anyhow::Result<u8>` (the exit code).
  Per file: read → transform → compare → write or report. Collect
  per-file errors with `anyhow::Context` and keep going.
- `main.rs`: parse, call `run`, `std::process::exit(code)`.

### 6.6 `io.rs` — the in-place write

Naive `fs::write(path, new)` can destroy the file if the process dies
mid-write. Do it atomically:

1. Write the new content to `<path>.sqllint.tmp` in the same directory.
2. `fs::rename` the temp file over the original — atomic on POSIX.

Five lines, and a crash can never leave a half-written file. Also:
compare old vs new first and **skip the write entirely when nothing
changed** (keeps timestamps honest and makes `--check` trivial: it's the
same comparison without the write).

---

## 7. Build order (milestones)

Do them in order. Each has a definition of done — don't move on until
it passes. Test-first where it makes sense (`cargo test -p sqllint`).

**M0 — CLI skeleton.** `cli.rs`, `lib.rs` with a `run` that just prints
what it would do, `main.rs` with exit codes.
*Done:* `cargo run -p sqllint -- upper x.sql --check` parses, `--help`
shows both commands, bad args exit non-zero.

**M1 — `keywords.rs`.** The lists + `is_keyword`.
*Done:* unit tests — `is_keyword("select")` true, `is_keyword("SELECT")`
true, `is_keyword("users")` false, `is_keyword("selection")` false.

**M2 — `lexer.rs`.** `lex` + `render` for every token type.
*Done:* round-trip tests pass on every input you can think of, including
`'it''s'`, `-- c`, `/* c */`, `a<=b`, `""`, empty string. This is the
milestone where you'll spend the most time — that's fine, it's the heart.

**M3 — `upper.rs`.** The casing pass.
*Done:* the exact example from §1 upper-cases correctly with the string
literal and comment untouched. Idempotency test: `upper(upper(s)) ==
upper(s)`.

**M4 — wire up `upper`.** `io.rs` atomic write, `--check`, multi-file,
exit codes.
*Done:* manual test — make a scratch `.sql` file, run with and without
`--check`, confirm file changes only without the flag; `--check` exits 1
when changes are pending, 0 when clean; `upper` twice = once.

**M5 — `format.rs`.** Layout state machine, casing reusing M3's helper.
*Done:* golden tests — (input, expected output) pairs, including the §1
example, a multi-statement file, a subquery, and `COUNT(*)` vs `IN (...)`
spacing. Idempotency: `format(format(s)) == format(s)` — if this fails,
your rules fight each other; fix before moving on.

**M6 — wire up `format`.** Same as M4.
*Done:* run it on a real `.sql` file of yours, read the diff, tweak rules
until it makes you happy. Try it on your ugliest real query.

---

## 8. Testing strategy

- **Unit tests** in each module (`#[cfg(test)]`): keywords, each lexer
  token type, upper, format rules one at a time.
- **Golden tests** for `format`: `(input, expected)` string pairs in a
  table — one `#[test]` loops over all of them and prints a diff on
  failure (`assert_eq!` on the whole string; the panic message IS your diff).
- **Idempotency** everywhere: running any command twice must equal once.
- **Property test (optional stretch):** round-trip `render(lex(s)) == s`
  for random `s` — `proptest` is already in your workspace deps.
- **End-to-end** in `tests/cli.rs` with `tempfile`: write file, run `run()`
  through the lib, assert on-disk content and exit codes.

Must-have test cases:

| Input | Expected behavior |
|---|---|
| `select 'select' from t` | string untouched |
| `select x -- select from where` | comment untouched |
| `select count(*) from t` | `COUNT(*)` — no space before `(` |
| `where id in (1,2)` | `IN (1, 2)` — space kept |
| `select a from t; select b from u;` | blank line between statements |
| `where id in (select id from x)` | subquery broken open, indented |
| empty file / file with only comments | unchanged, exit 0 |
| file already formatted | no write, `--check` exits 0 |

---

## 9. Known v1 limits (accept these, don't gold-plate)

- `AND`/`OR` always indent one level, even nested inside parens —
  approximate, fine for v1.
- Deeply nested subqueries: indent tracking handles one level well,
  gets approximate deeper.
- `CASE … END` blocks stay on one line.
- No dialect awareness — one keyword list for everything you use.

## 10. Parking lot (do NOT build now)

`--diff` mode, config file (indent size, keyword casing style), stdin
support (`-`), lint rules (`SELECT *`, missing `WHERE`), CI pre-commit
hook, dialect detection. Write ideas here as they occur, build none of
them until v1 is done and you've used it for a week.
