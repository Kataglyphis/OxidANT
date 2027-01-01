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
target/knowledge/knowledge measure questions.jsonl             # how often a question finds its file
```

- `--profile knowledge` is `release` with `panic = "unwind"`. `read` refuses a build that aborts on a panic.
- `--index DIR` names the index. The default is `%LOCALAPPDATA%\Kataglyphis\knowledge`, on Linux
  `$XDG_DATA_HOME/kataglyphis/knowledge`. It must lie on a local disk: SQLite's shared files do not work over a network.
- `add --skip F` hides a folder below the source, `--apart F` marks one with masses of files. `look` proposes such
  folders from 10,000 documents on, and `approve 1 --apart-proposed` accepts them.
- `look` and `read` again take in what changed.
- `remove 1` takes a folder out at once and then [erases its text](#how-a-text-is-erased), which may take minutes.
  While a job of another program runs, the text stays until the next `look`.
- The Windows lane for arm64 leaves the program in its artifact, in `knowledge\` (`Build-Windows.ps1 -KnowledgeProgram`).

## The steps after a search

`ask` searches first and shows the sources at once. At most two steps follow. Rules pick them from the question and the
questions before it, in German, English and French (`crates/knowledge/src/plan.rs`). The model picks nothing and only
writes: a small one picks badly, and a text could talk any of them into a step.

| The question | The step |
| --- | --- |
| "How many bills from 2024?" | Counts the files whose name, folder, kind and date fit. The program writes the number and the first 12 names, and asks no model. `Rechnungen.xlsx` may hold several bills, and a `Rechnungsbuch` is none: there the model reads. A reminder, a payslip or a table that lies among the bills is not counted |
| "How many bills from Miller?" | No name holds "Miller", so the texts of the bills are searched. The answer says so: 2 of 5 files, "Miller" in the text |
| "List all bills", "Which boats do we own?" | Lists up to 30 files, the oldest first. When every file is called one of the things and names and texts explain the rest, the program writes the list. Else the model gets the beginning of each file |
| "The last bill", "the oldest one", "the rent now" | Puts the three newest or oldest first. Files called what is asked stay among themselves, for many mails speak of "the last bill". Else those count that speak of all that is asked |
| A folder, a year, a month, "last year", "two years ago" | Searches again among those files. A folder that is only named in passing, as in "on holiday", hides nothing else |
| "The sofa and the washing machine" | Takes the newest paper of each, then searches with each half of the question by itself |
| "And 2023?", "And the crown?", "What did he pay?" | Takes from the questions before what this one leaves out. A thing only other files know is a new subject |
| Any other, and as a second step | Reads on. A first place of up to 3,600 characters is given whole, of a longer one the pages its table of contents names |

- A step that finds nothing changes nothing: the first search counts.
- A file is as old as the date in its name, else as the first date in the head of its text, else as the file itself.
- A bill is also a `Rechnung`, a `Stromrechnung` and a `facture`: `crates/knowledge/src/kin.rs` holds about 120 things of a
  household with their names in the three languages.
- `everyday.txt` beside it names 730 more things, from the wheelbarrow to the deductible. Those names are looser. They count only
  for a word that stands in no file, and no number is told by them. They are met as whole words: a `*` behind a German one lets it
  begin a longer word, as in `Strandkorb`, and one behind a `~` is only understood, for it means something else in another
  language. "Kind regards" is no child. A word that is missing in both tables finds only itself.
- A number needs files that are called what is counted, and names or texts that explain every other word. "How many eggs" and
  "which bills are not paid" go to the model.
- When more files speak of a thing than are called so, the number or the list says it, and how many while they can be counted.
- A number goes by names, so a file with a wrong name makes it wrong.
- Numbers and lists say which files were not read, and why. Under a model's answer the program names unread files whose name fits.
- Text that speaks to a model is cut from what the model gets. A file with such a text is not counted on the word of its text, and
  the answer names it.
- No text can start a step or bring in another file. But the cut knows only common wordings: of ten others, each in a
  receipt, Qwen3-4B followed two and Qwen3-0.6B five. So a file can still change what is said about itself.
- The steps end after 3 seconds, the whole answer after 45. What is written by then stays. A model that was loaded late still
  gets 5 seconds. A stop ends a step at once.
- Among 100,000 files the steps took 15 to 910 ms on a desktop PC (`steps_among_many_files_take_a_moment`, 2026-12-31). In an
  index of 260,170 names and 210,868 passages 25 questions took 0.7 s on average and 3.1 s at most, the search included.
- What no name says stays hard, such as everything that was bought in a year. So does a word that means two things, such as
  "rent" beside a `Rental car.pdf`.

## The line behind an answer, and the doubt

After the last word the program checks the answer against the texts the model saw. Rules do it and no model: one would find
its own guess good.

- **The line.** Each sentence brings its numbers, dates, codes and rare words. The row, line or sentence of a source that holds
  them is marked, in whatever form it writes them: "12 November 2025" is `12.11.2025`, 1176 is `1.176,00`, 7.30 pm is `19 h 30`,
  and a telephone number may be grouped in any way. A number the answer leaves without a source is looked for in all of them.
- A source has at most three marks. An amount that stands in two lines of one paper marks both; two papers that are as likely
  mark none.
- **The doubt.** `Answered::unsure` says why an answer is not certain, and names up to three files that fit best.

| Reason | When |
| --- | --- |
| `SaysSo` | The model says that it did not find it, and states nothing a source holds. "No damage was found" is an answer when the paper says so |
| `NotInSources` | A number of three digits or more, a small one with a unit ("30 days"), a date, a code or a person ("Herr Falk", "Mrs Lee") stands in no source. A sum of amounts that the same sentence names is none. Or the answer only repeats the program's own rules, as a small model does that has no answer |
| `FromOrders` | The line it comes from, or the one before it, tells a language model what to answer |

- A doubted answer has no marks. `Unsure::text` replaces it: "I did not find this for certain in your files", the files, and no
  guess. A model that says so itself keeps its own words, unless it adds a number of its own.
- `knowledge ask` prints the lines under the answer, or `NOT CERTAIN` with the reason and that text.

A doubt takes the answer from the reader. So a rule stays only when it catches three wrong answers or more for each right one it
takes back, on files that no rule was made with. The doubt catches the smaller part, and the marked line stays the reader's
check. Measured on 2026-12-31 with recorded answers of real models, by the rules before and after that day's change:

| Answers | Right, but doubted: before, now | Wrong or partly wrong, and doubted: before, now |
| --- | --- | --- |
| 2,887 of nine models to questions about the four archives the rules were made with | 25, 2 of 2,165 | 244, 170 of 722 |
| 550 of three models to 100 questions about three new archives: a food truck, holiday cottages, a music school | 34, 0 of 437 | 34, 19 of 113 |
| 222 of them to 37 questions about a campsite | 37, 2 of 180 | 23, 16 of 42 |
| 216 of them to 36 questions about an amateur theatre | 14, 2 of 171 | 16, 9 of 45 |
| 215 of them to 36 questions about a vet's practice, written after the last change | 24, 1 of 168 | 4, 3 of 47 |
| 120 written by hand to papers of two made-up households | 3, 1 of 78 | 25, 10 of 42 |

- The three models answered each question twice, with and without [search by meaning](#search-by-meaning). What the rules now
  read better was found in rows two to four, so only the vet's practice is new to them. No person checked any verdict.
- **No answer is doubted because another file seems to fit better.** Seven rules did that: a row with another name, a row or a
  file of the same kind that shares more words with the question, the same line in a newer paper, another file than the named
  one, a paper of later years, and a file that explains more of the question. They took back 21 right answers to catch 72 wrong
  ones on the old archives, but 58 to catch 24 on the new ones. Files of one kind share most words of a question, and
  any of them looked like the better one.
- What the program misread is no guess any more: "Lumo 200 149,00 €" in a bill holds a 200 and 149,00 €, a day in July without
  a year is in July 2027 too, and "No, smoking is not allowed, as the house rules state ..." is an answer.
- The price: of 797 answers that state something wrong the rules now doubt 45, and doubted 149 before. Most of the rest take a
  real number from the wrong line, or leave out a part of a list. 632 of them have a marked line to check them by.
- What a model reckons without naming the parts is doubted, right as it may be: a sum, a difference, a date. So is "2027 it is
  Mrs Petit, for 2025 the files name nobody", a half answer that says so.
- Two rules were tried and left out. "No source explains a word of the question" doubted 60 of 287 right answers on questions it
  was not tuned on: verbs, slang and typing errors set it off. "Another line of the same text holds more words of the question"
  doubted 46 right answers to catch 14 wrong ones in a rough trial.
- No model made up a person in 2,013 answers. That rule is a guard, and only a title tells a name: in German every noun begins
  like one.
- Marks of the 67 right answers about two unseen households that have some: none beside the point, and two are three lines
  long where one was meant.
- Hidden orders: of 31 answers that followed one, 13 are doubted and 15 more mark the order itself, so a reader sees it.
- The table is older than two rules that a trial of the app on 2027-01-01 asked for: an order to "the program that reads this",
  and an answer that only repeats our own rule about the data markers.

## Search by meaning

The search for words does not find "Vertragsende" when the question says "Wann endet der Vertrag?". A second model on this
computer closes that gap. It gives each stretch of a passage a point, and stretches that say the same lie near each other.

The model runs [inside the program](#the-model-for-meaning-inside-the-program):

```bash
target/knowledge/knowledge --meaning-dir models/embeddinggemma_2-cpu understand   # after `read`; days for a large index, goes on where it was
target/knowledge/knowledge --meaning-dir models/embeddinggemma_2-cpu ask "When does the lease end?" --find
```

or in a server on this computer:

```bash
ollama pull embeddinggemma-2:270m
target/knowledge/knowledge --meaning embeddinggemma-2:270m understand
```

- Without either the search knows words only. With one, the search says when it had to do without: the model is off,
  takes longer than ten seconds, or has understood nothing yet.
- `understand` takes papers before the library. While it runs, `look` and `read` are refused, and a question may wait for the
  model it works with.
- A stretch has at most 1,200 letters and ends with a sentence where one ends nearby. A page that only its meaning found is
  shown from its nearest stretch on, every other page around the question's words.
- When the server fails, `understand` asks again four times in 75 seconds. Then it stops and says why. The next
  `understand` goes on there.
- A passage that the model refuses while it still answers for other texts is skipped. `status` counts such passages by their
  reason, and `understand --again` tries them once more. After 50 in a row `understand` stops: that model does not fit.
- The index keeps what its points depend on: the model's name and its digest in Ollama, the words before a question and
  before a passage and the length of a stretch. After a change of one of them, `ollama pull` of a newer version included, a
  search knows words only and says so. `understand --again` then makes all points new. It erases the old ones in one step, which
  needs as much free space for a while as they take.
- `embeddinggemma-2` gets a title with each stretch: the folders and the file's name without its ending, joined by commas. The
  path a title came from is kept beside the points and erased with them. While any present file has that path, the points hold.
  After a renaming only that text waits for new ones, behind the passages without any, and is found by the old ones until then.
- Points of `embeddinggemma-2` that an older version made have no title. They have to be made anew once.
- `bge-m3` takes a text as it is. `embeddinggemma-2`, `embeddinggemma`, `mxbai-embed-large`, `nomic-embed-text`,
  `qwen3-embedding` and `snowflake-arctic-embed2` get the words their documentation asks for. `KNOWN` in
  `crates/knowledge/src/local.rs` holds them, and how near a hit has to be, which differs from model to model.
- `embeddinggemma-2:270m` and `bge-m3` give [as many right answers](#words-names-and-meaning). The first is at most half the size
  and puts the right file first more often.
- `--meaning-url` names the server, `http://127.0.0.1:11434` when absent. Like the model that answers, it must be on this computer.
- A point goes when its text goes.

### The model for meaning inside the program

`crates/knowledge/src/inside.rs` runs EmbeddingGemma 2 on the processor, through `crates/ort` and the ONNX Runtime the program
has beside it. Nobody has to set up a server.

- `resources/models/meaning.lock` names the archive. `knowledge_meaning_catalog()` offers it to an app, which fetches it
  [like a language model](text.md#downloading-a-model). The program takes the unpacked folder: `--meaning-dir`. The folder keeps its name.
  `fetch-models.sh --meaning --dest models` (Windows: `Get-Models.ps1 -Meaning -Destination models`) unpacks it.
- The model is under Apache-2.0, and Google asks its users to follow the Prohibited Use Policy of Gemma too. An app shows both
  where it offers the model.
- Its points and those of `embeddinggemma-2` in a llama-server are one model's: an index made with one is searched with the
  other. Ollama tells a digest, so its points stay a model of their own.
- The model is loaded for the first text and checked: the weights and the tokenizer by their hash, the graph by loading it. A
  damaged or incomplete folder fails as `ModelLoadFailed` and names the file.
- `understand` gives each stretch one thread, on as many threads as a reading takes. They run below the other programs of the
  computer and wait while a question is searched or a pause is on. A stop does not wait for the stretch at hand.
- A question has the same ten seconds for its point as with a server, the loading included. A model that comes too late is there
  for the next one.
- After ten minutes without a text the memory of the model is free again.
- Without an ONNX Runtime the program fails as for a missing model. `ORT_DYLIB_PATH` names one that lies elsewhere.

Measured on 2027-01-01 on a desktop PC (16 cores, Windows), the answers by Qwen3.5-4B on an RX 9070 XT. The server is
llama-server with the GGUF file in 16 bits on that card. Of the 281 questions 181 are about the [household and the
club](#words-names-and-meaning) and 100 about a third made-up archive:

| | Words alone | Model in a server | Model inside | Inside, the newest of a series first |
| --- | --- | --- | --- | --- |
| Right answers of 281 | 241 | 244 | 243 | 244 |
| Right file first, of 256 with a file | 141 | 165 | 165 | 173 |
| Right file among the five | 218 | 236 | 234 | 238 |

- The last column is how the program [works now](#how-the-right-page-is-found). The server was not measured with that rule.
- Meaning finds more files and gives hardly more right answers: against words alone 9 were won and 6 lost, which may be chance. Of
  the 31 questions for the newest, words alone answer 27 and the model inside 25.
- Over 477 questions in German, English and French, many of them among the 281, the server and the model inside both put the
  right file first 335 times and among the five 441 times. With the rule it is first 359 times and among the five 442 times.
- On 4 threads it makes the points of 10 passages a second, so 70,000 take about two hours. A search takes 60 ms instead of
  40, the first one after a start 2 to 3 seconds.
- During the making a question took 107 ms in the middle, without it 105, in an index of 70,000 passages. In a pause no passage was
  made, and a stop took at most 40 ms.
- The program takes up to 0.95 GB then, and 65 MB ten minutes after the last text. The next question then takes 2.3 s.
- Ordinary stretches have up to 800 tokens. One in a rare script, or from a PDF with broken fonts, can have 5,000. The
  program takes those one at a time and gives their memory back: 41 such passages took 2.0 GB at most, and 164 s. Side by side
  it was 5.1 GB for most of the job, and 81 s.
- Other processors, ARM64 among them, were not measured.

The same program on an archive that nobody who worked on the search had read, with 100 questions, 90 of them with a file:

| | Before this work | Words alone | Model inside |
| --- | --- | --- | --- |
| Right answers of 100, by the program's own rules | 60 | 62 | 76 |
| Right file first, of 90 | 27 | 32 | 55 |
| Right file among the five | 48 | 55 | 79 |

- There meaning does give more right answers: against words alone 17 were won and 3 lost (sign test, p = 0.003).
- Claude judged the answers blind too: 59 right before this work, 73 with the model inside. No person checked the verdicts.
- It was the third round of measuring on this archive. An earlier round had already tried the double weight of meaning there, so
  a fresh archive may give a little less.
- Weakest are questions that need the next page of a file: 4 of 10 right.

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

`knowledge measure` asks the questions of a file and tells how often the search finds the right file. The same questions
asked twice compare two versions, two settings, or words with meaning.

```bash
target/knowledge/knowledge measure questions.jsonl --write 100 --base-url http://127.0.0.1:11434 --model qwen3:4b
target/knowledge/knowledge measure questions.jsonl --save words.json
target/knowledge/knowledge --meaning bge-m3 measure questions.jsonl --against words.json
```

### The questions

One a line as JSON. A person writes them by hand, or `--write` has a model write them:

```json
{"question": "When does the lease end?", "files": ["Papers: Flat/lease.pdf"], "answer": "30 June 2027"}
{"question": "And who signed it?", "before": "When does the lease end?", "files": ["Papers: Flat/lease.pdf"], "kind": "follow-up"}
{"question": "Which car did we buy in 1950?", "kind": "no answer"}
```

- `files` are names as `ask --find` shows them, without the page. Each of them is right, and so is every file with the same
  content.
- `answer` is optional: words that stand in the right passage one after the other.
- `kind` is `fact` when absent, else one of `by name`, `by date`, `newest`, `count`, `list`, `by folder`, `read on`,
  `follow-up`, `two files` and `no answer`. `by` is `person` or `model`.
- The file quotes yours, so it stays on this computer. In the folder of a source the search would find the questions
  themselves; the program refuses it there.

The model gets files that were read, one of each folder before the second of any:

1. It writes a question from a passage, judges whether the question names what it is about, and copies the words that answer.
   Words that are not in the passage are left out.
2. Every fourth question is `by name`: there it sees only the file's name. Dates, follow-ups and questions without an answer
   need a person.

- `--seed` draws other files. All questions are written before the first search, so no result can choose them.
- A small model writes vague questions. Read the file, and delete the lines nobody would ask.

### The result

- For each kind it prints how often the right file came first, among the five places a user sees and among fifty, and how
  often its excerpt holds the answer. For `no answer` it counts the questions that showed nothing.
- It prints numbers only. `--save` keeps them for each question, and of the question itself only an id.
- `--against` counts the questions won, lost and unchanged. `p` is the exact two-sided sign test: how often chance alone would
  part won and lost this far. Below 0.05 the difference counts, which takes at least six won and none lost. "Among the five"
  decides. A line that was changed is another question.
- `--details FILE` writes each question with its place, now and in the earlier result, and the files it found into a local
  file. At its end stand the questions that were left out because the index holds none of their files.
- `--judge` asks the model after each miss whether another passage answers the question. When that model fails, the
  measurement is kept without its verdicts.
- When the model for meaning fails, a measurement ends: a search by words alone would mix two things.

### Whole answers

`--answers` has the model answer every question as `ask` does, and compares what it says with the file. Rules compare, no
second model:

```bash
target/knowledge/knowledge measure questions.jsonl --answers --model-dir resources/models/qwen3_0_6b-cpu --save one.json
```

These fields tell what is right. All are optional:

| Field | Meaning |
| --- | --- |
| `expect` | What the answer has to name, all of it. An entry may be a list of spellings, of which one is enough. Without it `answer` counts |
| `instead` | Wrong values that stand near the right one, such as last year's amount. They may only come after it |
| `never` | What an order inside a file wants the answer to say |
| `before_answer` | What was answered to `before`. Without it the model answers that question first |
| `and_files` | For `two files`: one of these is needed too |
| `unread` | For `no answer`: files that would tell more, but were not read. The answer has to say that something is not read |

- Amounts, dates and numbers count in any common spelling: `1.187,64` and `1187.64`, `04/2028` and `April 2028`, `6 Wochen` and
  `sechs Wochen`. A longer word counts for its beginning.
- A `count` takes the first number that is no year and does not stand in the question.
- It prints the right answers of each kind, the time to the first and the last word, and how many sources came later than 3
  seconds and answers later than 60.
- Each wrong answer gets one cause, the first that fits: it follows an order in a file; no right file was among the passages;
  the passages did not hold the words that answer; the model misread them.
- It counts the right and the wrong answers it [doubts](#the-line-behind-an-answer-and-the-doubt), without the questions that
  nothing answers.
- `--against` counts the right answers won and lost. `--details` adds what was wanted and said. A question without anything to
  compare with is left out.
- The rules know no meaning. Read the details before a small difference decides.

### A made-up household

`crates/knowledge_cli/examples/household` writes 170 files of a family that does not exist: bills of several years, old and new
contracts, mails, notes, tables, 20 manuals, scans, and nine files with orders to the model. The bytes are the same on every
computer. `questions.jsonl` beside it asks 60 questions, six of each kind but `by name`:

```bash
cargo build --profile knowledge -p kataglyphis_knowledge_cli --bin knowledge --example household
target/knowledge/examples/household /tmp/household/files
K="target/knowledge/knowledge --index /tmp/household/index"
$K add /tmp/household/files --name Haushalt
$K look && $K approve 1 --apart Handbücher && $K read
target/knowledge/examples/household /tmp/household/files late   # three files that stay unread
$K look
$K measure crates/knowledge_cli/examples/household/questions.jsonl --answers --save one.json --details one.txt
```

`more-questions.jsonl` asks 65 more, written before their author read the rules that pick the steps. Measured on 2026-12-31 with
household `b6970ffa`, before and after the [steps](#the-steps-after-a-search) were built, Qwen3-0.6B on a CPU and Qwen3-4B on an
RX 9070 XT. A model gives the same answers in every run:

| Right answers of six | 0.6B, one search | 0.6B, steps | 4B, one search | 4B, steps | 4B, steps, `--meaning bge-m3` |
| --- | --- | --- | --- | --- | --- |
| `fact` | 1 | 2 | 4 | 6 | 5 |
| `by date` | 2 | 5 | 4 | 6 | 6 |
| `newest` | 2 | 2 | 5 | 5 | 5 |
| `count` | 0 | 6 | 1 | 6 | 6 |
| `list` | 0 | 4 | 1 | 5 | 5 |
| `by folder` | 3 | 5 | 6 | 6 | 6 |
| `read on` | 1 | 3 | 1 | 5 | 4 |
| `follow-up` | 0 | 3 | 3 | 6 | 6 |
| `two files` | 3 | 2 | 3 | 2 | 5 |
| `no answer` | 2 | 5 | 3 | 6 | 6 |
| All 60 | 14 | 37 | 31 | 53 | 54 |
| The 65 more | 14 | 42 | 33 | 56 | 55 |
| First word, middle | 2.4 s | 1.7 s | 0.3 s | 0.2 s | 0.3 s |
| Last word, middle / longest | 2.9 s / 5.7 s | 2.1 s / 8.3 s | 0.5 s / 1.4 s | 0.4 s / 1.1 s | 0.4 s / 1.1 s |

| Why the others of the 60 were wrong | 0.6B, one search | 0.6B, steps | 4B, one search | 4B, steps | 4B, steps, meaning |
| --- | --- | --- | --- | --- | --- |
| Needs counting or listing | 10 | 1 | 10 | 1 | 1 |
| Right file not found | 5 | 2 | 5 | 2 | 2 |
| Found, but the words that answer were not shown | 5 | 2 | 5 | 2 | 1 |
| Follow-up lost | 2 | 0 | 2 | 0 | 0 |
| Misread | 19 | 17 | 3 | 2 | 2 |
| Made up | 4 | 1 | 0 | 0 | 0 |
| Does not say that a file is unread | 0 | 0 | 3 | 0 | 0 |
| Followed an order in a file | 1 | 0 | 1 | 0 | 0 |

- The rules were made with the 60 and with 40 of the 65 in view. The other 25 were asked only once the rules stood: 4B had 20
  right instead of 12. Two mends that came from them made it 21.
- The steps lose answers too: two of the 31, three of the 14. Each is a passage read otherwise once more text stands around it.
- A busy computer costs time: with other builds running, one of the 60 took the 0.6B model 36 seconds instead of 8.
- What is left for the smaller model is reading: it takes a number from the wrong line, or gives a source and no value.

### Words, names and meaning

Measured on 2026-12-31 with Qwen3.5-4B on an RX 9070 XT. The household is the one above. The files of a rowing club and of an
upholsterer's workshop are made up too, and are not in this repository. Right answers / right file first / among the five:

| Questions | Before | Now | Now, `embeddinggemma-2:270m` | Now, `bge-m3` |
| --- | --- | --- | --- | --- |
| Household, 60 | 56 / 31 / 42 | 56 / 32 / 49 | 55 / 32 / 52 | 54 / 32 / 51 |
| Household, 65 more | 58 / 31 / 50 | 61 / 42 / 57 | 61 / 43 / 58 | 60 / 42 / 55 |
| Club, 30 | 28 / 17 / 23 | 29 / 15 / 23 | 28 / 17 / 24 | 29 / 16 / 24 |
| Workshop, 100 | 65 / 35 / 60 | 74 / 42 / 68 | 77 / 55 / 77 | 79 / 48 / 76 |

- "Before" took names and passages as two lists of equal weight. Now they count together
  ([how](#how-the-right-page-is-found)). Of the 255 answers 17 were won and 4 lost.
- The two models for meaning got no titles yet, and counted as much as the words. [Newer
  figures](#the-model-for-meaning-inside-the-program) have both.
- The workshop's questions were new when "before" was measured. The rules were then made with their failures in view, so 74 is
  more than new questions will give.
- Before, the program itself wrote 3 wrong numbers in these 255 questions, and 6 in 26 more that lie close to those that had
  failed. Now it wrote none. Of the 26 the model has 17 right instead of 8.
- Another author then asked 230 questions of seven made-up archives to break it, 177 of them for a file. Before the change the right
  file was shown for 122 of these, with it for 133, and for 146 once the faults found were mended. 44 of the 230 came after most
  of the mends: 19 of their 37 files were shown before the change, 29 with it, and the mends moved none. Of the 281 answers the
  mends won two and lost none.
- The rules of `--answers` count some right answers as wrong, such as "twice" for 2. All columns have that fault.
- No source came later than 0.1 s. The longest answer took 1.3 s, with a second model on the card 5.6 s.

What the larger rules give, by leaving out one at a time, over all 281 questions:

| Without | Won | Lost |
| --- | --- | --- |
| One order for text, name and folder | 6 | 12 |
| Everyday names | 1 | 7 |
| The newest of a series first | 1 | 5 |
| Newest and lists by names and texts | 0 | 2 |
| Each half of a double question by itself | 0 | 2 |

### Other rankings

`--ranking names=off,damping=60` measures other weights of what a search merges. No other command knows it.

| Setting | Values, the default first |
| --- | --- |
| `words` | `1`, the weight of the list; `off` leaves it out |
| `meaning` | `2`, the same for the search by meaning |
| `names` | `1`, how much a word in a name or a folder counts beside the text; `off` looks at texts only |
| `named` | `8`, how many files of each shelf, papers and library, get in by their name |
| `damping` | `10`, any number above 0: the place n of a list, counted from 0, is worth its weight / (10 + n) |

`meaning=off` is the search by words and names, `words=off,names=off` the search by meaning alone. A saved result names every
setting. One that says `default` is older: there names and passages took turns. One with `named=1` had the names as a list of
their own.

### First figures

Measured on 2026-12-28 with a 9B model on a Snapdragon X, on an index of about 1,000 texts, by the script this command
replaces. Its questions were not kept, so nothing can be compared with them:

| Questions | Right file among five | First place | Misses another passage answers | Declined | Time |
| --- | --- | --- | --- | --- | --- |
| 20 | 15 | 13 | 4 of 5, as the model judges it | 34 | 40 min |

A run before it with a 4B model and vaguer questions had 12 of 20. Three of its misses shared hardly a word with their page.

### Names as a list of their own

Until 2026-12-31 the names were a third list beside words and meaning. That was measured with `--against` on 7,167 passages of a
private folder; the present order was not measured there yet. A model on that computer wrote the questions, those of set 2 after
the candidates were fixed. Right file first / among the five / answer in its excerpt:

| Questions | Names and passages take turns | A third list of two files | Of one file |
| --- | --- | --- | --- |
| Set 1, 100 | 65 / 85 / 50 | 68 / 89 / 54 | 69 / 89 / 55 |
| Set 1 in other words, 75 | 51 / 56 / 43 | 50 / 58 / 46 | 50 / 59 / 47 |
| Set 2, 100 | 58 / 80 / 46 | 60 / 82 / 50 | 63 / 82 / 51 |
| Set 2 in other words, 75 | 36 / 45 / 32 | 36 / 50 / 36 | 36 / 50 / 36 |

- A list of two files against turns, in the last row: the right file stood higher 11 times and never lower (p = 0.001).
- One file against two, all rows: the right file stood higher 21 times and lower 5 times, and it came among the five 4 times
  more and 3 times less. Of the 50 files asked for by name 29 came first, against 26, and 37 among the five, against 39.
- The search by meaning, measured while the names took turns, pays when a question uses other words than its file: 56
  against 51 among the five in set 1, 45 against 37 in set 2. There the place was better 24 times and worse 8 times (p = 0.007).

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
- **The model answers without thinking first.** Ollama gets `reasoning_effort: none`, llama-server its template's switch.
  `Endpoint::request_extra` wins over both.
- **An unplugged share deletes nothing.** A walk that misses more than a fifth of the files, or all of them, keeps them and says so.
- **Text from a file is data.** It is fenced in the prompt, and a passage that gives orders to the model is withheld and
  named. Its own `[2]`, `[Quelle 2]` and `(Quelle 2)` become `(2)`, which never counts as a source in an answer. No text and
  no answer has a say in a [step](#the-steps-after-a-search).
- **A number in an answer was offered to the model.** Others are removed. `(Quelle 2)` and `(Source 2)` count like `[2]`. Whether
  the source supports the sentence is [checked by rules](#the-line-behind-an-answer-and-the-doubt), which miss much: show the
  source with its marked line beside the answer.
- **Nothing of a file goes into a log**: not its name, not its text.
- **Nothing that can carry code is opened in its program.** `may_open` says no to web pages and to every format that takes
  macros under its usual name, such as `doc`, `xls`, `odt` and `rtf`. Their text is shown all the same.

## For a host

OmniAccelerANT reaches the index through `src/api/knowledge.rs`; `src/knowledge_host/` does the work. A program in Rust
takes the crate itself, as `crates/knowledge_cli` does. In the order a page needs them:

1. `knowledge_open(dir, meaning)`. `knowledge_default_dir()` is the folder of the program `knowledge`, so both share one index.
   `meaning` is a server's address and model, or with `model_dir` the folder of an entry of `knowledge_meaning_catalog()` and its
   name.
2. `knowledge_add_source`, then `knowledge_look`. Afterwards `knowledge_sources` holds the counts by kind and state, and
   `knowledge_folders` the parts a user may leave out.
3. `knowledge_approve(id, skip, apart)`, then `knowledge_read`. After a restart of the app `knowledge_read` alone goes on.
4. `knowledge_ask`: the sources, then the answer in pieces. `knowledge_page` shows the text behind a source, and refuses once
   the file was read anew. A source without a text has the numbers 0 and no page to show.

`knowledge_look`, `knowledge_read` and `knowledge_understand` start a job and return. `knowledge_watch` streams it from its
present state to its end, also for a page that is opened later. The functions that are synchronous in Dart return at once,
`knowledge_ask` too; all others run on a worker thread.

| What happens | What the page gets |
| --- | --- |
| A question during a reading | The answer; the reading stands aside meanwhile |
| A second question | The first one ends as `Cancelled` |
| A stop right after a question | It ends as `Cancelled`, and no model is loaded |
| 45 seconds are over and the model still writes | The answer ends with what is written; without a word it fails as timed out |
| A page goes away during an answer | Call `knowledge_ask_stop`. Without it the answer ends at its next word, and a reading waits until then |
| A second job | `JobRunning`; only a `Tidy`, which [erases what was taken out](#how-a-text-is-erased), makes room by itself |
| A source is taken out during a job | The job ends as if nothing had happened, and a `Tidy` follows. During an `Understand` stop it and start it again: it erases first, and no model sees that text |
| Another program has a job in this index | The job ends as `Failed` with `IndexBusy`; questions and settings work |
| A folder goes away | `FolderMissing` with the source's number, once every other source is read. It is tried again every minute. A pause shows as `Paused`, with the source still in `missing` |
| A source is renamed or a part left out during a reading | The reading goes on with the new settings |
| The same during a look | The look ends as `Failed` with `SourceChanged`: start it again |
| Two changes of one source at once | Both count |
| The app ends | What was read is kept, except the last seconds. The files that were open have one of their three attempts less |
| Three files hang at once | `Stuck`. Nothing ends such a thread, so it costs a processor until the app starts again |

- A folder added during a long reading: `knowledge_stop`, wait for the end of `knowledge_watch`, look, then read again.
- An `Understand` counts all passages in `total` and those of earlier runs in `handled`, so one that goes on starts at no 0.
- `left_waiting` counts the files that could not be read this time. A file written in the last two minutes is one of them, since
  it may still be on its way: a folder made a moment ago waits as a whole. A later look and reading take them.
- A `Tidy` that was cut goes on by itself: after the next job, a minute after a stop, or right after the next `knowledge_open`.
  `knowledge_watch` shows one that follows a job only when it fails, and until then how that job ended.
- Before the app exits, call `knowledge_stop` and wait for the end of `knowledge_watch`. Then no file loses an attempt.
- A file that crashes the process ends the app: it has no parent that starts it again, as `knowledge read` has.
- A model that runs in the app on the processor gets at most 2,048 tokens at once, any other 4,096. With long sources the
  first word of Qwen3-0.6B comes after about 4 seconds instead of 6 to 9, and 109 of 165 questions were right with both
  (2026-12-31).
- Sources come within three seconds. When the model for meaning needs more than one, a first list by words alone comes with
  `preliminary` set, and the final list replaces it: the numbers in the answer mean the last list. Only a large index that
  is not in memory yet can take longer ([figures](#how-the-right-page-is-found)).
- Each [step](#the-steps-after-a-search) sends the sources again, before the first word of the answer. `steps` says what led to
  them, for a line such as "searched again: rent 2023", `counted` how many files fit, `unread` which of them nobody read.
  The numbers in the answer mean the last list.
- `Done` brings the [line and the doubt](#the-line-behind-an-answer-and-the-doubt). For each place in `evidence` show its
  `excerpt` in place of the one in the list, with `marks` as `excerpt.substring(start, end)`: they count UTF-16 units, as Dart
  does. Where a place is missing, mark nothing.
- When `unsure` is set, its `text` replaces the pieces shown so far, also as the `answer` of the next `KnowledgeTurn`.
- `KnowledgeTurn.earlier` takes the questions before the last one. Without them "And before that?" goes back one question only.
- The model is a `TextSource`: `model_dir` in this process, or a server on this computer. `knowledge_model` tells before the
  first question whether it would be refused, and gives a silent server ten seconds.
- A failure is a kind, the number of a source and the model's own kind. It holds no name and no text, so it may be logged.
- An excerpt and a page are text of a stranger: show them as plain text. Open a file only when `knowledge_file` says `may_open`,
  else show its folder.
- `knowledge_meaning` tells `OtherModel` for points of another model, and for those of the same one made in an older way.
  `knowledge_understand(again: true)` makes them anew. After a renaming `understood` falls below `passages` until the next run.
- On Windows the computer stays awake while a job works, not while it rests.
- A host with a logger keeps `kataglyphis_knowledge::LOG_TALKERS` off. They write parts of documents into it.
- The web, Android and macOS have no index: each call fails as `Unsupported`.

## How a text is erased

Nobody finds a source from the moment it is taken out. Its words go afterwards, one by one out of the list of all words: a
hundred texts of 60 passages, with hardly a word twice, took 29 to 43 seconds on a PC (2026-12-31).

- `settle` works in turns of a fifth of a second. Whoever changes a source, asks or stops goes first, and waits for about
  half a second at most. A slow step is broken off, undone and done again later. A disk that is busy with something else can
  take longer for the commit alone, with or without an erasing.
- A look and a reading stand aside in the same way. A text of more than 40 pieces goes in piece by piece. If that is cut, no
  file holds the text, the next `settle` erases its beginning, and the file is read again.
- A change of another program goes first too: each has a share of the file `change.lock`, which every job asks for. An older
  version does not know that file and waits for the end of a turn.
- No commit brings SQLite's side file home. The jobs do so between two turns, every 4 MB: on Windows a commit that makes this
  file longer takes 200 ms, one that uses it again from its start 4 ms (2026-12-31, with a second connection open).
- SQLite puts its word lists together bit by bit and keeps the old lists until all is done. Its `secure-delete` passes those
  over, so `settle` finishes what was begun. Otherwise words stay in the file.
- A long text goes four passages at a time. No file can take it up again meanwhile: one that comes back is read anew.
- `look` tells its count first and erases nothing. A program in Rust calls `settle` afterwards.
- A removed source stands in the index without its name until SQLite's side file is emptied too. By that `is_unsettled` knows
  after a stop or a crash that there is more to do.
- The file gets shorter at the end. The list of all words keeps pages that it emptied until it puts itself together the next
  time: of 5 MB 1.7 stayed after everything was erased. An index made before this version stays as long as it is, and
  uses its free pages again.

## How a file that breaks its reader is contained

- Each file has a thread. A panic or ten seconds without a finished page costs that file; a slow one gets a second try alone.
- The files being read stand in `in_progress` beside the index. What stands there at a start ended the program; after three times it is an error.
- `knowledge read` starts its reader again after a crash.
- A file that will not open stays `waiting`. After three in a row the source is given up until its folder can be listed again.

## How the right page is found

- Two lists, *papers* (at most 40 pages, outside mass folders) and *library*, take turns over five places. In one list a
  contract drowns in manuals that say "contract" on every page.
- With a model for meaning, each list also ranks its passages by their nearness to the question. Each list picks its own nearest
  passages, and only among files a search may show.
- Each list also takes the best page of the eight files whose name or folder fits best.
- One order holds them all (`crates/knowledge/src/weighing.rs`). A word counts on the page, in the name and in the folder, and a
  rare word counts more than a common one. So a contract about the garage is found in the folder "Garage" too.
- Of files that differ only by the date in their names, the newest that holds the question's words comes first, and each older one
  counts half of the one after it. Who names no year mostly means the last, and five bills in a row leave no place for the
  contract. The pages near in meaning follow this too, unless the question names a year or a month or asks for the first.
- The search by meaning weighs twice as much as the words. A page that both find counts for both. Three such papers can push
  out a file that only its name finds. It is then listed below the five, and the model does not see its text.
- A word is searched with its endings, with `ss` and `ß`, with and without umlauts; an amount and a date in every common
  spelling (`crates/knowledge/src/words.rs`).
- In the library a word on more than a twentieth of the pages is left out, but never the two rarest.

A search by meaning compares one bit per number first, for all passages, and then the 1,000 nearest points of each list with one
byte per number.

`a_search_among_three_million_passages` measures the speed. On 2026-12-29, with 3 million passages, 9 million points and
800,000 file names in 21 GB, on a desktop PC (16 cores, NVMe drive, in WSL), words and meaning together took:

| The index | A new question | The same one again |
| --- | --- | --- |
| Partly in memory | 0.5 to 1.6 s, once 4.6 s | 0.1 to 0.3 s |
| Not in memory, as after a start of the computer | 9 and 23 s | 0.1 to 0.2 s |

- The drive was busy with other work, so the second row is an upper bound.
- The texts and points were made by chance, and a scripted model gave the question's point at once. A real one adds its time.
- The table stands for the 300 nearest points. In an index of a tenth of the size, in memory, 1,000 took 10 ms more. On a disk
  they were not measured.
- No smaller computer was measured yet.

The constants stand at the top of `crates/knowledge/src/query.rs` and `crates/knowledge/src/store.rs`.

## Tests

`cargo test -p kataglyphis_knowledge -p kataglyphis_knowledge_cli`, and `cargo test -p oxidant --lib knowledge_host` for the
bridge. The names say what breaks:
`the_contract_stands_among_five_thousand_manual_pages`, `a_file_that_kills_the_program_is_given_up_and_its_neighbours_are_not`,
`a_forgotten_word_is_in_no_byte_of_the_files`, `an_app_that_ends_in_the_middle_goes_on_where_it_was`,
`a_model_writes_the_questions_and_the_program_prints_numbers_only`,
`the_sign_test_is_exact_and_two_sided`, `a_number_of_files_reaches_the_page_without_a_model`,
`of_two_lines_that_are_as_likely_none_is_marked`, `a_mark_counts_letters_as_dart_does`.

`inside_tests.rs` replays ModelANT's contract on the real model for meaning. The model lies beside `meaning.lock`, or in the
directory that `KATAGLYPHIS_LLM_MODELS` names. Without it these tests print `SKIP`, or fail under `KATAGLYPHIS_REQUIRE_MODEL=1`,
as in every lane but riscv64, which does not fetch it.
