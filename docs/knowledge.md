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
target/knowledge/knowledge measure --base-url http://127.0.0.1:11434 --model qwen3:4b   # how often a question finds its file
```

- `--profile knowledge` is `release` with `panic = "unwind"`. `read` refuses a build that aborts on a panic.
- `--index DIR` names the index. The default is `%LOCALAPPDATA%\Kataglyphis\knowledge`, on Linux
  `$XDG_DATA_HOME/kataglyphis/knowledge`. It must lie on a local disk: SQLite's shared files do not work over a network.
- `add --skip F` hides a folder below the source, `--apart F` marks one with masses of files. `look` proposes such
  folders from 10,000 documents on, and `approve 1 --apart-proposed` accepts them.
- `look` and `read` again take in what changed.
- The Windows lane for arm64 leaves the program in its artifact, in `knowledge\` (`Build-Windows.ps1 -KnowledgeProgram`).

## Search by meaning

The search for words does not find "Vertragsende" when the question says "Wann endet der Vertrag?". A second model on this
computer closes that gap. It gives each stretch of a passage a point, and stretches that say the same lie near each other.

```bash
ollama pull bge-m3
target/knowledge/knowledge --meaning bge-m3 understand    # after `read`; days for a large index, goes on where it was
target/knowledge/knowledge --meaning bge-m3 ask "When does the lease end?" --find
```

- Without `--meaning`, and when that model is off, the search knows words only. It then says so and still answers.
- `understand` takes papers before the library and stands aside while an answer is written.
- A stretch has at most 1,200 letters and ends with a sentence where one ends nearby. A page that holds no word of the
  question is shown from its nearest stretch on.
- When the server fails, `understand` asks again four times in 75 seconds. Then it stops and says why. The next
  `understand` goes on there.
- A passage that the model refuses while it still answers for other texts is skipped. `status` counts such passages by their
  reason, and `understand --again` tries them once more. After 50 in a row `understand` stops: that model does not fit.
- The index keeps what its points depend on: the model's name and its digest in Ollama, the words before a question and
  before a passage, the nearness that counts as a hit and the length of a stretch. After a change of one of them, `ollama
  pull` of a newer version included, a search knows words only and says so. `understand --again` then makes all points new.
- `bge-m3` takes a text as it is. `embeddinggemma`, `mxbai-embed-large`, `nomic-embed-text`, `qwen3-embedding` and
  `snowflake-arctic-embed2` get the words their documentation asks for (`PREFIXES` in `crates/knowledge/src/local.rs`).
- `--meaning-url` names the server, `http://127.0.0.1:11434` when absent. Like the model that answers, it must be on this computer.
- A point goes when its text goes.

## A folder or a network drive on a Windows PC

1. Put `knowledge.exe` into a folder on the PC's own disk. The index goes to `%LOCALAPPDATA%`, also for files on a network drive.
2. Name the folder: `.\knowledge.exe add D:\Papers --name Papers`, or `.\knowledge.exe add \\SERVER\Share --name Share`.
   Prefer the `\\SERVER\Share` form: a drive letter exists only in the session that connected it.
3. `.\knowledge.exe look` counts the files and opens none. Read the counts and the proposed mass folders.
4. `.\knowledge.exe approve 1 --apart-proposed`, then `.\knowledge.exe read`. The PC stays awake meanwhile. Ctrl+C stops it,
   and the next `read` goes on.
5. `.\knowledge.exe status` shows what was read, what waits and why files failed.

An SSH session does not see the network drives of the person who is signed in. `Start-KnowledgeTask.ps1`, beside the
program in the artifact, runs a command in that person's session, without a window and without a time limit:

```powershell
.\Start-KnowledgeTask.ps1 look
.\Start-KnowledgeTask.ps1 read                       # Stop-ScheduledTask KataglyphisKnowledge ends it; the next start goes on
.\Start-KnowledgeTask.ps1 '--meaning' bge-m3 understand
Get-Content .\knowledge-task.log -Tail 3             # the output of the last command; it may name files
```

## Measuring the search

`knowledge measure` tells how often a question finds its file:

1. It draws files that were read, one of each folder before the second of any.
2. A model on this computer writes one question from a passage of each. The model then judges whether the question names what
   it is about. This comes before the search, so a result cannot choose the questions.
3. The search runs. A copy of the file counts as the file.
4. After a miss the model judges whether another passage answers the question.

- It prints numbers only. `--show` adds the questions and the files' paths, which quote your files.
- `--questions 20` and `--seed 1` are the defaults. On an unchanged index a seed draws the same files, so two versions can be
  compared. Use the same model for both.
- A small model writes vague questions. Compare numbers of one model only, and look at some questions with `--show`.
- It writes nothing, and a `read` beside it waits until it ends.

Measured on 2026-12-28 with a 9B model on a Snapdragon X, on an index of about 1,000 texts, by the script this command
replaces:

| Questions | Right file among five | First place | Misses another passage answers | Declined | Time |
| --- | --- | --- | --- | --- | --- |
| 20 | 15 | 13 | 4 of 5, as the model judges it | 34 | 40 min |

A run before it with a 4B model and vaguer questions had 12 of 20. Three of its misses shared hardly a word with their page.

## What is read

| Kind | Files | State after reading |
| --- | --- | --- |
| Text | PDF, HTML, plain text and code | `read` |
| Office | `docx`, `doc`, `dot`, `odt`, `rtf`; `xlsx`, `xlsb`, `xls`, `ods`; `pptx`, `ppt`, `pps`, `odp` | `read` |
| Mail, books | `eml`, `msg`, `mbox`; `epub` | `read` |
| Scan | A PDF page with a picture and fewer than 50 letters | the page is noted; a PDF of such pages is a `scan` |
| Later | Photos, sound, film | found by name, never opened |
| Refused | Files with a password or copy protection, files over 256 MB | `locked`, `too_large` |
| Not read | Archives and everything else | `unsupported` |

- One content is stored once, however many files hold it.
- Once a version can read a format, `look` takes in what the index held as `unsupported`; the files need no change.
- Word is read from version 6 on, PowerPoint from 97 on. Older files are an `error`.
- A small file that would fill the memory is an `error` too: an `xlsb` that repeats a name millions of times, 100,000 slides.
- An attachment is found by its name. Its text is read only where it is saved as a file of its own.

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
- **Nothing that can carry code is opened in its program.** `may_open` says no to web pages and to every format that takes
  macros under its usual name, such as `doc`, `xls`, `odt` and `rtf`. Their text is shown all the same.

## How a file that breaks its reader is contained

- Each file has a thread. A panic or ten seconds without a finished page costs that file; a slow one gets a second try alone.
- The files being read stand in `in_progress` beside the index. What stands there at a start ended the program; after three times it is an error.
- `knowledge read` starts its reader again after a crash.
- A file that will not open stays `waiting`. After three in a row the source is given up until its folder can be listed again.

## How the right page is found

- Two lists, *papers* (at most 40 pages, outside mass folders) and *library*, take turns over five places. In one list a
  contract drowns in manuals that say "contract" on every page.
- With `--meaning`, each list also ranks its passages by their nearness to the question. A passage high in both rankings comes first.
  Each list picks its own nearest passages, and only among files a search may show.
- Names of files and folders are a third list, merged into both.
- A word is searched with its endings, with `ss` and `ß`, with and without umlauts; an amount and a date in every common
  spelling (`crates/knowledge/src/words.rs`).
- In the library a word on more than a twentieth of the pages is left out, but never the two rarest.

A search by meaning compares one bit per number first, for all passages, and then the 300 nearest points of each list with one
byte per number.

`a_search_among_three_million_passages` measures the speed. On 2026-12-29, with 3 million passages, 9 million points and
800,000 file names in 21 GB, on a desktop PC (16 cores, NVMe drive, in WSL), words and meaning together took:

| The index | A new question | The same one again |
| --- | --- | --- |
| Partly in memory | 0.5 to 1.6 s, once 4.6 s | 0.1 to 0.3 s |
| Not in memory, as after a start of the computer | 9 and 23 s | 0.1 to 0.2 s |

- The drive was busy with other work, so the second row is an upper bound.
- The texts and points were made by chance, and a scripted model gave the question's point at once. A real one adds its time.
- No smaller computer was measured yet.

The constants stand at the top of `crates/knowledge/src/query.rs` and `crates/knowledge/src/store.rs`.

## Tests

`cargo test -p kataglyphis_knowledge -p kataglyphis_knowledge_cli`. The names say what breaks:
`the_contract_stands_among_five_thousand_manual_pages`, `a_file_that_kills_the_program_is_given_up_and_its_neighbours_are_not`,
`a_forgotten_word_is_in_no_byte_of_the_files`,
`a_measurement_prints_numbers_and_shows_the_files_only_when_asked`.
