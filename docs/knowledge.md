# Your own files

`crates/knowledge` (`kataglyphis_knowledge`) answers questions about folders the user names. It reads the files once into
an index on this computer, finds the passages that fit a question and lets a model on this computer answer from them.
Linux and Windows.

## The program

```bash
cargo build --locked --profile knowledge -p kataglyphis_knowledge_cli
target/knowledge/knowledge add /path/to/folder --name Papers   # prints the source's number
target/knowledge/knowledge look                                # counts the files, opens none
target/knowledge/knowledge approve 1
target/knowledge/knowledge read                                # hours for a large folder; Ctrl+C stops it cleanly
target/knowledge/knowledge ask "When does the lease end?" --base-url http://127.0.0.1:11434 --model qwen3:4b
target/knowledge/knowledge ask "When does the lease end?" --find   # the passages only, no model
```

- `--profile knowledge` is `release` with `panic = "unwind"`. `read` refuses a build that aborts on a panic.
- `--index DIR` names the index. The default is `%LOCALAPPDATA%\Kataglyphis\knowledge`, on Linux
  `$XDG_DATA_HOME/kataglyphis/knowledge`. It must lie on a local disk: SQLite's shared files do not work over a network.
- `add --skip F` hides a folder below the source, `--apart F` marks one with masses of files. `look` proposes such
  folders from 10,000 documents on, and `approve 1 --apart-proposed` accepts them.
- `look` and `read` again take in what changed.
- The Windows lane for arm64 leaves the program in its artifact, in `knowledge\` (`Build-Windows.ps1 -KnowledgeProgram`).

## What is read

| Kind | Files | State after reading |
| --- | --- | --- |
| Text | PDF, `docx`, `pptx`, `xlsx`, `xls`, `ods`, `eml`, HTML, plain text and code | `read` |
| Scan | A PDF page with a picture and fewer than 50 letters | the page is noted; a PDF of such pages is a `scan` |
| Later | Photos, sound, film | found by name, never opened |
| Refused | Password-protected files, files over 256 MB | `locked`, `too_large` |

One content is stored once, however many files hold it.

## Rules

- **The folders are never written.** Every access goes through the trait `Files`, which can only list and open.
- **Only a model on this computer is asked.** `LocalModel` is the only model type `ask` takes. It accepts a loopback address
  or the model in this process. `Endpoint::local_only` then ignores proxies and redirects, and a model Ollama runs in
  its cloud is refused. A local server is trusted beyond that, not proven.
- **An unplugged share deletes nothing.** A walk that misses more than a fifth of the files, or all of them, keeps them and says so.
- **Text from a file is data.** It is fenced in the prompt, its bracketed numbers are rewritten and a passage that gives
  orders to the model is withheld and named.
- **A number in an answer was offered to the model.** Others are removed. That the passage supports the sentence is not
  checked, so show the source beside the answer.
- **Nothing of a file goes into a log**: not its name, not its text.

## How a file that breaks its reader is contained

- Each file has a thread. A panic or ten seconds without a finished page costs that file; a slow one gets a second try alone.
- The files being read stand in `in_progress` beside the index. What stands there at a start ended the program; after three times it is an error.
- `knowledge read` starts its reader again after a crash.
- A file that will not open stays `waiting`. After three in a row the source is given up until its folder can be listed again.

## How the right page is found

- Two lists, *papers* (at most 40 pages, outside mass folders) and *library*, take turns over five places. In one list a
  contract drowns in manuals that say "contract" on every page.
- Names of files and folders are a third list, merged into both.
- A word is searched with its endings, with `ss` and `ß`, with and without umlauts; an amount and a date in every common
  spelling (`crates/knowledge/src/words.rs`).
- In the library a word on more than a twentieth of the pages is left out, but never the two rarest.

A search over 800,000 file names and 1.2 million passages takes one to two seconds on a desktop PC.

The constants stand at the top of `crates/knowledge/src/query.rs` and `crates/knowledge/src/store.rs`.

## Tests

`cargo test -p kataglyphis_knowledge -p kataglyphis_knowledge_cli`. The names say what breaks:
`the_contract_stands_among_five_thousand_manual_pages`, `a_file_that_kills_the_program_is_given_up_and_its_neighbours_are_not`,
`a_forgotten_word_is_in_no_byte_of_the_files`.
