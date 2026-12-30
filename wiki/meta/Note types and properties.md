---
type: meta
aliases: [Schema]
summary: Reference for note types, front matter properties, statements, links and callouts.
---

Every note is a Markdown file that starts with YAML front matter (Obsidian calls these *properties*). The `type` property decides which folder the note lives in and which other properties it may have.

`dlt schema` prints what this page describes as a list: every type, every property with the notes that may have it and the values it takes, every relation with where it starts and where it leads, and the parts of a setup. It is made from the tables that the linter itself checks notes against, so it is never behind the tool; `--json` gives it as data.

The wiki has two layers. **Statements** are notes that hold exactly one definition, assumption, result or conjecture, with its source and its relations to other statements recorded as properties. **Articles** explain a topic in prose and show the statements they need by embedding them. A statement exists once, however many articles show it.

## Types

| `type` | Folder | What it is |
|---|---|---|
| `concept` | `concepts/` | Article on an idea or mechanism, such as the neural tangent kernel. |
| `phenomenon` | `phenomena/` | Article on an empirical regularity, stated independently of its explanation. |
| `framework` | `frameworks/` | Article on a mathematical toolkit, such as random matrix theory. |
| `model` | `models/` | Article on a solvable model system, such as the random features model. |
| `architecture` | `architectures/` | Article on a family of networks, such as transformers. |
| `foundation` | `foundations/` | Article on background mathematics or basic machine learning. |
| `open-problem` | `open-problems/` | Article on a question the field has not answered. |
| `definition` | `definitions/` | Statement: one definition. |
| `assumption` | `assumptions/` | Statement: one condition on a setup that results can cite, or a named set of such conditions. |
| `result` | `results/` | Statement: one theorem, heuristic result or empirical finding. |
| `conjecture` | `conjectures/` | Statement: one conjecture or hypothesis. |
| `paper` | `papers/` | One publication: its bibliographic data and what it shows. |
| `notation` | `notation/` | A list of symbols that mean the same thing on every page. |
| `hub` | `hubs/` | A curated list of articles on one question or facet. It may say what type of page it lists, with `lists`. |
| `meta` | `meta/` | A page about the wiki itself. |

## What a page is, is decided where it is planned

The type of an article is not chosen by whoever writes it. The hubs plan the articles, and they say what each one is:

- A hub that is a catalogue of one type says so with `lists:` in its properties. [[Phenomena]] has `lists: phenomenon`, and every page on its list is a phenomenon.
- An entry of a list says it for itself, in brackets after the link: `- [[Transformers]] (architecture) — theory specific to attention-based sequence models.`
- A page about which no hub says anything is a `concept`.
- A family of the catalogue in the brackets plans a definition that is an entry of that family: `- [[GELU]] (activation) — the Gaussian error linear unit.` See [Entries of the catalogue](#Entries of the catalogue).

A page has one type: two hubs cannot give it two. A note has the type that the hubs give it, and the linter reports a note that has another. `dlt wanted` shows the type of every planned page, and `dlt new "Name of the page"` creates it with that type, in the right folder, with the hubs that list it as its `home`.

## The sections of an article

Each type of article has an outline: the headings of its template in `meta/templates/`. A concept has *Intuition*, *The smallest model that shows it*, *Formal statement*, *Evidence and limits* and *Relation to other ideas*, and so on for each type. Every article has the sections of its type, in that order, and each of them holds something. It may have further sections of its own between them. A section that has nothing to report says so in a sentence. Only a `stub` may lack sections or leave them empty. What a template tells the author to write, in its placeholder sentences and its comments, does not stay in the page.

## File names

The file name is the name of the note, and it is what wikilinks use. Write it as a short noun phrase in sentence case: `Neural tangent kernel.md`. Use only ASCII letters, digits, spaces and `- , ' ( )`, and a dot between two letters or digits, as in the version of a model (`DeepSeek-V3.1.md`). If the proper title needs other characters, put it in `title`. A name has at most 150 characters: a file with a longer name cannot be checked out on Windows, where a path is limited to 260 characters. The linter reports a longer one (`long-file-name`).

- A result is named by what it says: `Optimal ridge regression is monotone in the sample size.md`.
- When a definition would have the name of an article, add `(definition)`.
- Paper notes are named by citation key: the first author's surname, the year and the first significant word of the title, in lower case, as in `belkin2019reconciling.md`.
- A definition, assumption, result or conjecture with fewer than 60 words of its own, not counting its `quote` block, has its page like any other, but the page asks search engines not to list it yet. Say what it means and where it is used, and it is offered to them.
- When you rename a note, keep the old name in `aliases` so that links and web addresses keep working. Every alias has a web address of its own, which leads to the note, so an alias must not spell the address of another note: `Main-theorem` would take the address of `Main theorem`.

## Properties of every note

| Property | Meaning |
|---|---|
| `type` | One of the types above. Required. |
| `summary` | One sentence, at most 240 characters, that says what this is. Required. It is shown under the title, in search results and in link previews. |
| `title` | Display title, if it differs from the file name. Required for papers. |
| `aliases` | Other names that should resolve to this note: abbreviations, synonyms, plurals. In the list of a search engine a page carries its abbreviation after its title, and a hub goes by the alias that begins with its title and says the subject in full (`Open problems in deep learning theory`). |
| `tags` | Tags for Obsidian. The tool does not read them. |

## Properties of hubs

| Property | Meaning |
|---|---|
| `lists` | The type of the pages that the hub lists, if it is a catalogue of one type. See [What a page is](#What a page is, is decided where it is planned). |
| `symbol` | A short formula that stands for the hub, as LaTeX and at most 32 characters, written in single quotes: `symbol: '\nabla\mathcal{L}'`. The site shows it beside the hub's name: in the sidebar, on the front page, on the hub's own page and wherever a page links to the hub. It is an emblem and declares no symbol; it has to render, and no two hubs have the same one. A hub without one gets a warning. |

## Properties of papers

| Property | Meaning |
|---|---|
| `title` | The full title of the paper. Required. |
| `authors` | Every author, in the paper's order and with the name in full. A group that signs a paper is an author; the colon that a record puts after the group's name is not, and the linter warns about it (`nameless-author`). Required. |
| `year` | The year of publication. Required. |
| `venue` | Where the paper appeared. |
| `arxiv`, `doi`, `url` | The arXiv identifier, in quotes as `"1812.11118"`; the bare DOI; or a full web address. A paper note has at least one of the three, and it leads to that paper. |
| `review`, `checked-by` | As for articles. |

## Properties of articles

| Property | Meaning |
|---|---|
| `home` | The hub or hubs the article belongs to. Required. |
| `prerequisites` | Notes a reader should know first. Must not form a cycle. Also used by paths. The page and its pack show the reading path: these notes with what they rest on in turn, each after its own prerequisites. |
| `frameworks`, `models`, `architectures` | The frameworks the article uses, the model systems it is studied in, the architectures it concerns. |
| `explains` | The phenomena it explains. |
| `status` | How well the field understands the subject. Required for concepts, phenomena and open problems. |
| `review` | How far the page has been checked: `stub`, `draft`, `source-checked`, `independently-checked` or `expert-reviewed`. Required. [[Contributing]] says what each means and who may set it. |
| `image` | The figure that is the picture of the page, by the name that `dlt figures` lists. Needed only when the page shows no figure in its text. See [Figures](#Figures). |

The values of `status` for articles:

| Value | Meaning |
|---|---|
| `established` | The central claims are proved or have been reproduced many times. |
| `partial` | Understood in restricted settings; open in general. |
| `contested` | The literature disagrees about the claim or its explanation. |
| `open` | Largely unexplained. |

## Properties of statements

| Property | Used by | Meaning |
|---|---|---|
| `rigor` | result | How the result is known: `proved`, `heuristic` (a derivation that is not rigorous, such as a replica calculation) or `empirical`. Required. |
| `kind` | result | What a proved result is called: `theorem` (the default), `proposition`, `lemma` or `corollary`. |
| `kind` | definition | What the definition defines: `object`, `quantity`, `property` or `procedure`. See [What a definition defines](#What a definition defines). A definition without it is an error. |
| `axis` | assumption, definition | The part of the setup that the note restricts: `data`, `target`, `architecture`, `initialization`, `objective`, `algorithm`, `regime` or `trajectory`. See [The setting of a statement](#The setting of a statement). An assumption has one, unless it only lists other conditions. |
| `independent-of` | result, conjecture | The parts of the setup on which the statement does not depend: it holds whatever is chosen there. Not on an empirical result. |
| `unreported` | result | The parts of the setup that the source of an empirical result does not report. |
| `shows`, `excludes` | result, conjecture | What the statement says occurs or holds in its setting, and what it says does not: a phenomenon, or a definition with `kind: property`. See [What a statement claims](#What a statement claims). |
| `quantity` | result, conjecture | The quantity that the statement determines, bounds or measures: a definition with `kind: quantity`. |
| `status` | conjecture | `open`, `proved` or `refuted`. Required. A conjecture is `proved` or `refuted` once the wiki holds the result that settled it: see "Open questions" below. |
| `provenance` | all statements | `published` or `original`. Required for results and conjectures. A definition or assumption without it counts as published. |
| `source` | all statements | The paper the statement comes from. Required for a published result or conjecture. |
| `locator` | all statements | Where in the source: "Theorem 1", "Section 4", "Eq. (12)". Give it whenever there is a source. |
| `author`, `date` | original statements | Who contributed it (a person, or a model and its version) and when, as `"2026-12-08"`. Required for original statements. |
| `about` | all statements | The articles the statement belongs with. Required for original statements, which articles do not embed. |
| `experiment` | result, conjecture | The experiment behind the statement, by the name that `dlt experiments` lists. Required for an original empirical result. On a published statement it is a numerical check in one case, and the page says so. |
| `review` | all statements | How far the note has been checked. Required. |
| `checked-by` | every note with `review` | Who checked the note: a person, or a model and its version. Required when `review` is `source-checked`, `independently-checked` or `expert-reviewed`, and not allowed otherwise. It is nobody who wrote the note: for an original statement not the `author`, and for any note none of the writers that the history of the repository names. |
| `frameworks`, `models`, `architectures`, `explains` | all statements | As for articles. `models` and `architectures` name the page of the model system or the architecture that the statement holds for: see [The setting of a statement](#The setting of a statement). |

### The setting of a statement

Every result and every conjecture holds somewhere. It says where by the **conditions** it holds under, and each condition restricts one part of the setup. A theorem and an observation name their conditions in the same way, so that the two can be compared part by part.

**The parts of a setup.** A setup consists of seven parts, and an eighth value holds what is assumed beyond the setup:

| `axis` | What a condition on it fixes | For example |
|---|---|---|
| `data` | The distribution of the inputs, or the dataset. | [[Isotropic Gaussian covariates]] |
| `target` | How the labels arise: the target function, the noise, the task. | [[Linear model with additive noise]] |
| `architecture` | The function class: the network, its activation, its widths and depth. | [[Activation with a linear envelope]] |
| `initialization` | The initialization and the parameterization. | [[NTK parameterization]] |
| `objective` | The loss, the explicit regularization, and what is assumed of the loss as a function of the parameters. | [[Smooth decreasing loss with an exponential tail]] |
| `algorithm` | How the parameters are found: the estimator, or the optimizer with its learning rate, batch size and stopping time. | [[One-pass SGD]] |
| `regime` | Which sizes are large and in what proportion: width, depth, samples, dimension, time. | [[Proportional asymptotics]] |
| `trajectory` | What is assumed about the run itself and is not guaranteed by the setup: that the loss falls below a threshold at some time, that the parameters stay bounded. | |

`trajectory` is no part of the setup. A result that needs a condition there is conditional on what training does, which nobody chooses, and its page shows the condition as such.

Where two parts could claim a condition:

- A penalty that is added to the loss, such as a ridge penalty, belongs to the `objective`. Early stopping and dropout belong to the `algorithm`.
- What is run, and for how long, is the `algorithm`. Which size is large, or is taken to infinity, is the `regime`.
- What is assumed of the loss as a function of the parameters, such as smoothness or a manifold of minimizers, is the `objective`, whatever data and network the loss comes from.
- A condition on the inputs and the labels together, such as separability, names both `data` and `target`.

**A condition is a note with an `axis`.**

- An **assumption** is one condition, and its `axis` names the part of the setup that it restricts. It names two parts where the condition is joint by nature. An assumption that would name three is several conditions, and the linter rejects it: write each as a note of its own. An assumption with no `axis` that is not a named set of conditions is an error too.
- A **definition** of something a setup is built from, such as a network, an estimator, a task or an initialization, names in `axis` each part of the setup that it fixes. A result that holds for the minimum-norm least squares estimator is then under the definition of that estimator, and nobody writes an assumption that repeats the definition.
- **The setup of an experiment** is made of conditions of the same kind. The dataset is a condition on the `data`, the optimizer on the `algorithm`, the loss on the `objective`. Each is a short note, written once and named by every result that was observed with it: a definition with an `axis` for a thing that has a name, such as a dataset, an optimizer or a loss, and an assumption for a condition on one, such as label noise or a learning rate below a bound. A statement gives the numbers of one experiment, such as a learning rate or a number of epochs, in its text.
- An assumption without an `axis` is a **named set of conditions**: the standing assumptions of a paper, or a model with everything it fixes. It restricts nothing itself, and names at least two conditions in `assumes` or links to them in its statement.

**A statement names its conditions** in `assumes`, or links to an assumption in its text. A definition is a condition of the statement only where `assumes` names it: a statement may mention an estimator without being about a setup that uses it. A condition that is stated within another names that one in the same way, and a statement holds under everything that `assumes` leads to.

**What a statement does not depend on.** A result or a conjecture lists under `independent-of` the parts of the setup on which it does not depend: it holds whatever is chosen there. A bound that holds for every algorithm lists `algorithm`, and one that holds at every size lists `regime`. An estimator that is given in closed form has no initialization, so a result about it lists `initialization`. An observation shows no such thing. An empirical result names the conditions that were tried, and lists under `unreported` the parts that its source does not report. An experiment is run at the sizes it is run at, so an empirical result names a condition on the `regime` only where the finding is about one. `trajectory` is listed under neither property: a statement that assumes nothing about the run names no condition there.

For a statement, each of the seven parts of the setup therefore reads in one of four ways: under these conditions, whatever is chosen, not reported by the source, or not recorded. The last is a gap in the note and no claim.

**Several conditions on one part** read differently for a claim and for an observation. A theorem, a derivation or a conjecture is about the setups that meet all of them: its conditions hold together. An observation names the setups that were tried, each on its own: one found on two datasets names both, and says nothing about data that is both. A run that needs two things on one part, such as an optimizer and a stopping rule, is therefore one condition, which `implies` each of the two.

**Conditions are ordered.** A condition names in `implies` each weaker condition on the same part of the setup: every setup that meets the one meets the other. [[Isotropic Gaussian covariates]] implies [[Isotropic features with independent entries]]. In the same way a dataset implies the class of data it is one of, and an optimizer the family it belongs to. The order is written once, on the stronger condition, and `generalizes` is not used between two conditions. Two conditions that imply each other are one condition under two names, and the linter warns about them.

**A condition is written once.** Before writing one, look for it: `dlt new assumption "<Name>" --axis <part>` prints the conditions on that part whose names and summaries read most like the new name. If one of them is the condition you mean, name that one and delete the new file. If one of them is weaker than yours, or stronger, write yours and record the order in `implies`. `dlt change` points out a condition that a change adds when it reads like another on the same part and no order is recorded between the two (`condition-alike`, a warning): record the order, name the other in place of the new one, or say in the pull request how the two differ. The likeness is counted from the words, the rarer words more, and knows nothing of meaning: it says what to read.

**What the site makes of it.**

- The page of a result or a conjecture has a table "Where this holds", with a row for each part of the setup. Its pack has the same table.
- The page of a condition lists everything that holds under it, by how it is known, and so does the page of a named set.
- An article with two or more statements on its subject has a table "Under which conditions": a row for each condition that one of the statements names, under the part of the setup that it restricts, and a column for how a statement is known. It shows on which data, for which architecture and under which algorithm the subject is proved, and where it is only observed. `dlt known "<Name>"` prints the same.
- The page "Conditions" has a page for each part of the setup: its conditions, the weaker above the stronger, each with the statements under it, and the statements that name no condition on the part. `dlt conditions [<part>]` prints the same, `dlt conditions --unrecorded` the statements that leave a part out, and `dlt conditions --alike [<part>]` the pairs of conditions that read alike and have no order between them, the most alike first: each is one condition under two names, a condition and a weaker one, or two that only sound alike.
- `dlt compare "<A>" "<B>"` puts two statements side by side. On each part it says one of five things: the two hold in the same setups; every setup of the first is one of the second, so the second covers the first there; the reverse; the conditions differ, and the wiki records no order between them; or it is not known, because a note does not record the part or its source does not report it. A theorem covers an observation on a part when every setup that was tried meets every condition of the theorem there, which the wiki knows from `implies`. An experiment that names no condition on the `regime` stands beside a statement about a regime as a run beside a limit, and the two differ. `dlt compare "<A>"` prints the setting of one statement.

`dlt change` warns about a new result or conjecture that leaves a part of the setup out, and names the parts. Fill in what the source says. A part that is left out is a gap; a part that is filled in wrongly is a false claim, so where the source does not let you tell, leave it and say so in the pull request.

**Model systems and architectures.** A result also says in which model system or for which architecture it holds, with `models` and `architectures`, which name the page of the model system or of the architecture. The page may be written, or planned on the hub [[Model systems]] or [[Architectures]]. An empirical finding names the architectures it was observed in. A result about a network that is trained on a task from a model system, as a transformer on linear regression, names both.

An assumption or a definition that belongs to one model system names it in the same way. A statement that holds under such a condition is in that setting too, and need not say so again.

From this the site draws tables of what is known:

- An article has one for its subject, with a row for each setting and a column for each way of knowing: proved, heuristic, empirical, and conjectured for a conjecture that is open. It holds the results and open conjectures that the article shows, and those that name the article in `about`, `explains`, `shows` or `excludes`.
- A hub has one for its articles, in numbers, and the page "What is known" has one for every article. That page also lists the settings in which the wiki holds an observation or a conjecture on a topic and neither a proof nor a derivation.
- `dlt known` prints the tables, `dlt known "<article>"` the table of one article, and `dlt known --unplaced` the statements that name no setting. `--json` gives each as data.

A statement that names no setting stands in a row of its own, "No setting named". An empty cell says that the wiki holds no such statement, and no more than that. Original work is not in these tables.

`dlt change` warns about a new result or conjecture that names no setting, directly or through an assumption. Name it, or say in the pull request why the statement holds for no one model system or architecture.

### What a statement claims

The setting says where a statement holds. Three properties say what it claims there, so that the site can tell a statement in which a phenomenon occurs from one in which it does not, and can put together what is known about one quantity.

- `shows` names what the statement says occurs or holds in its setting: a phenomenon, or a property (a definition with `kind: property`). The observation of a peak in the test error of deep networks shows `[[Double descent]]`, and so does a theorem whose formula for the risk has the peak.
- `excludes` names what the statement says does not occur or hold in its setting. The theorem that ridge regression with the optimal penalty is monotone in the sample size excludes `[[Double descent]]`: under its conditions there is no peak.
- `quantity` names the quantity that the statement determines, bounds or measures, by its definition (a definition with `kind: quantity`). A statement that is only phrased in terms of a quantity names it in `uses`.

`explains` stays what it was: the statement says why a phenomenon occurs, by deriving it from something else. A statement can show a phenomenon and explain it. A statement that bears on a subject and says neither that it occurs nor that it does not names the article in `about`. On a conjecture, read "claims" for "says".

A statement shows a thing or excludes it, and not both: if a phenomenon occurs in one setting and not in another, these are two statements with two settings. Name what the source says and no more. A theorem about a model shows the phenomenon in that model and not in deep networks, and the setting of the statement says which model that is.

**What the site makes of it.** The table "Under which conditions" on the article of a phenomenon marks the statements that exclude it, so each row says under which condition the phenomenon is shown and under which it is ruled out. The list under the table says of each statement whether it shows, excludes or explains the subject, and the table of what is known marks a statement that excludes it. The page of a phenomenon, a property or a quantity lists the statements that name it, under "Shown by", "Excluded by" and "Statements about this quantity". `dlt known "<Name>"` prints the same.

### Explanations and the evidence for them

A phenomenon is easier to work on when its explanations are set against each other than when they are told one after another. The means for that are the properties above and no new type of note.

- **An explanation is a statement of its own.** It is a conjecture that says in a sentence or two why the phenomenon occurs, precisely enough that a result could speak against it, and it names the phenomenon in `explains`. An explanation that a paper offers has the paper as its `source` and keeps the paper's words in a `quote`. An explanation that is derived in a model is a result there, and names the phenomenon in `explains` too.
- **A result takes a side with `supports` or `contradicts`.** `supports` says that the result is what the explanation predicts. A result that every explanation of the phenomenon predicts decides nothing between them, and is best named by none. `contradicts` says that the two cannot both hold as stated: the result shows the phenomenon where the explanation says that it does not occur, or the reverse. A result in another setting than the one the explanation speaks of does neither; the page says so in its text.
- **What the result says decides, and not what its paper says of it.** Where the authors read their result as evidence and the wiki does not, or the reverse, a remark on the result says why.

The page of a phenomenon then has a section "Explanations and the evidence": a table with a row for each explanation, the results for it and against it, and where that leaves it. An explanation with nothing on either side is untested as far as the wiki can tell. Under the table are the results on the phenomenon that bear on none of the explanations. `dlt explanations "<Name>"` prints the same, and `dlt explanations` lists all phenomena with the number of their explanations.

### Relations between statements

These properties record how statements depend on each other. Write each relation once, on the note it starts from; the page of the other note shows the reverse automatically.

| Property | Points to | Meaning | Shown on the other note as |
|---|---|---|---|
| `assumes` | assumption, or a definition with an `axis` | The statement holds under this condition. | Assumed by |
| `uses` | definition, result | The statement is phrased in terms of this definition, or builds on this result. | Used by |
| `proof-uses` | definition, result | The proof of the result rests on this. | Used in the proof of |
| `generalizes` | any statement | The other statement is the special case obtained by restricting the setting. | Generalized by |
| `implies` | assumption, result, conjecture, or a definition with an `axis` | The other statement follows from this one. Between two conditions: every setup that meets this one meets the other. | Implied by |
| `supports` | result, conjecture | This result or conjecture is evidence for the other. | Supported by |
| `contradicts` | result, conjecture | The two cannot both hold as stated. | Contradicted by |

Some relations are read off the text, so that they cannot be forgotten. A link to a definition, result or assumption in the statement itself counts as `uses` or `assumes`. A link to a definition counts as `uses` even where the definition has an `axis`: a statement holds under a definition only where `assumes` names it. A link to a definition or result in a section named `Proof` counts as `proof-uses`. List a relation in the front matter only when the text does not link to the other note.

`assumes`, `uses` and `proof-uses` together must not form a cycle, and neither must `generalizes`.

The site draws these relations. Every page ends with its neighbourhood: the pages that lead to it and the pages it leads to, each under the relation that joins them. The graph shows all pages and all links. A relation that is missing from a note is missing from all three.

### What a definition defines

A definition says what it defines, with `kind`:

| `kind` | The definition is of | For example |
|---|---|---|
| `object` | A thing that statements are about: a model, a task, a kernel, a set. | [[Deep linear network (definition)]] |
| `quantity` | Something that is measured or computed and has a value: a risk, a margin, a rank. | [[Out-of-sample prediction risk]] |
| `property` | Something that holds or does not hold: of a network, of a solution, of a curve. | [[Strong neural collapse]] |
| `procedure` | A rule that yields parameters or a predictor: an estimator, an algorithm. | [[Iterative magnitude pruning]] |

An object, a property or a procedure that a setup is built from also has an `axis`, and is then a condition that a statement can hold under: see [The setting of a statement](#The setting of a statement). A quantity has none: it is measured in a setup and is no part of one.

### Entries of the catalogue

The catalogue holds the design choices of deep learning, the trained models built from them, and the datasets and benchmarks they are measured on. An entry of the catalogue is a definition with a `family`. It is the same note that results name in `assumes` and `uses`: [[Adam]] is the definition of Adam, and with `family: optimizer` it is also the row of Adam in the table of optimizers. There is no second note for it.

The family gives the definition further properties, which a definition without a family may not have. The site shows them in the box of the definition's page and in the table of the family, under "Methods, models and data", where entries can be sorted by any property and ticked to be compared side by side. `dlt compare "<Name>" "<Name>"` compares entries of one family in the terminal.

Every property of a family may be left out. What an entry leaves out is not known, or not disclosed: a closed model fills in only what its developer has published. The site shows a dash for it, and a comparison treats it as differing from nothing. Fill in what the source says and nothing more.

An entry has a `kind` and a `source`, as every published definition has, and the passage that defines it in a `quote` block. It also has an `axis`, unless it is a benchmark or a trained model. `dlt new definition "<Name>" --family <family>` writes the kind and the axis that the family usually has, and lists the properties of the family, empty. A note may change the kind and the axis that `new` wrote, as the source requires.

| Property | Points to | Meaning | Shown on the other note as |
|---|---|---|---|
| `family` | | The family of the catalogue that the definition is an entry of. | |
| `variant-of` | an entry of the same family | The entry that this one changes: RMSNorm changes layer normalization, AdamW changes Adam. | Variants |
| `built-from` | entries of any family | What the entry is made of, where no property of its family names it. | Used in |

A property of a family that takes entries, such as the `activation` of a trained model, names them as wikilinks, written or planned, and only entries of the family it takes: `normalization: "[[RMSNorm]]"`, or a list, `token-mixer: ["[[Multi-head latent attention]]", "[[Sliding-window attention]]"]`. What such a property names counts as `built-from`, and the named entry lists the model under "Used in". `variant-of` must not go round in a circle.

The page of an entry lists the statements that name it, in any relation: these are the findings about it.

The value of a property has one of these forms:

| Form | What it takes | For example |
|---|---|---|
| yes or no | `true` or `false`, or `yes` or `no` | `smooth: yes` |
| one of a list | one of the values that `dlt schema` lists for it | `decay: cosine` |
| one or more of a list | one value, or a list of them | `modalities: [text, image]` |
| count | a whole number, 0 or more | `layers: 61` |
| number | a number, 0 or more, as digits or in e-notation; the site writes it as 671 B | `parameters: 6.71e11` |
| text | text | `layer-pattern: "3 linear : 1 full"` |
| month | `YYYY-MM`, or a day as `YYYY-MM-DD`, in quotes | `released: "2024-12"` |
| web address | a full address | `config: https://...` |
| formula | LaTeX without dollar signs, in quotes, with the backslashes doubled | `formula: "\\max(0, z)"` |
| entries | a wikilink to an entry of the family it takes, or a list of them | `optimizer: "[[AdamW]]"` |

The families, with the kind and the axis that `dlt new` gives a new entry, and their properties:

| `family` | What it holds | Kind and axis | Its properties |
|---|---|---|---|
| `activation` | The nonlinearity of a unit. | object, architecture | `formula`, `smooth`, `monotone`, `bounded`, `positively-homogeneous`, `polynomial`, `gated` |
| `normalization` | Layers that rescale activations or weights by their statistics. | object, architecture | `normalizes-over`, `centres`, `learned-scale`, `learned-shift`, `batch-statistics` |
| `optimizer` | Rules that turn gradients into updates. | procedure, algorithm | `order`, `adaptive`, `momentum`, `decoupled-weight-decay`, `state-per-parameter`, `update-geometry` |
| `schedule` | How the learning rate changes over training. | procedure, algorithm | `warmup`, `decay` |
| `initialization` | How the parameters are drawn before training. | object, initialization | `distribution`, `variance-scaling`, `depth-scaled` |
| `positional-encoding` | How a sequence model is told where a token stands. | object, architecture | `scheme`, `learned`, `applied-to` |
| `token-mixer` | Attention and its alternatives. | object, architecture | `mechanism`, `cost-in-length`, `state`, `key-value-sharing` |
| `connection` | Residual and skip connections. | object, architecture | `topology`, `streams`, `mixing`, `constraint` |
| `routing` | How a mixture of experts sends tokens to experts. | object, architecture | `routing`, `top-k`, `load-balancing`, `shared-experts` |
| `regularizer` | Penalties and perturbations added to training. | procedure, objective | `penalizes`, `stochastic` |
| `loss` | The functions that training minimizes. | object, objective | `task`, `proper-scoring-rule` |
| `rl-algorithm` | Algorithms of reinforcement learning, and of training language models from rewards or preferences. | procedure, algorithm | `approach`, `on-policy`, `value-function`, `world-model`, `trust-region`, `baseline`, `action-space` |
| `environment` | Environments of reinforcement learning. | object, data | `action-space`, `observation`, `multi-agent`, `reward` |
| `dataset` | The data on which networks are trained. | object, data | `modality`, `task`, `examples`, `classes`, `input-size`, `synthetic` |
| `benchmark` | The tests on which trained models are scored. | object, no axis | `measures`, `domain`, `metric`, `items` |
| `trained-model` | Released models, open and closed. | object, architecture, which it may leave out | see below |

A benchmark has no axis because an evaluation is no part of the setup in which a network is trained. A trained model is given the architecture, since it is one network that a statement can hold for, and may leave it out. The properties of a trained model are in groups, which the box and the table show as such:

| Group | Its properties |
|---|---|
| Release | `developer`, `released`, `open-weights`, `license`, `modalities`, `config` (the address of the published configuration file, where the numbers of an open-weight model are read) |
| Size | `parameters`, `active-parameters`, `layers`, `width`, `ffn-width`, `head-dimension`, `attention-heads`, `key-value-heads`, `vocabulary`, `context-length`, `tied-embeddings` |
| Attention | `token-mixer`, `layer-pattern`, `positional-encoding`, `qk-norm` |
| Feed-forward | `activation`, `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` |
| Residual stream | `normalization`, `norm-placement`, `connection` |
| Pretraining | `training-tokens`, `optimizer`, `schedule`, `batch-size`, `precision`, `multi-token-prediction`, `data` |
| Post-training | `post-training` (entries of the families `rl-algorithm` or `loss`), `reasoning-mode`, `distilled-from` |

`dlt schema` lists every property of every family with the form and the values it takes, and what it means.

An entry is named as any definition is. Where an article has the name already, the entry adds `(definition)`, as in `Batch normalization (definition)`, and the tables of the catalogue leave that out. A hub plans an entry with its family in brackets, and `dlt new "<Name>"` then creates it with its family.

### Open questions

The page [[Open problems]] lists the questions that the field has not answered, and `dlt open` prints the same. The hub plans the problems by topic. The table of the problems that have an article and the tables of the conjectures are written by nobody: they are made from the notes.

- **An open problem** is an article of the type `open-problem`, which the hub [[Open problems]] plans. Its sections are the four things that make a question one to work on: the question, what is known, what a solution would have to show, and the approaches tried. The question is stated precisely by the open conjectures that the page shows. Where no source states a conjecture, the page says so, and the list says "no conjecture yet". Nobody writes a conjecture that no source makes as if it were published.
- **An open conjecture** is a conjecture note with `status: open`. The list shows the setting it is stated for, the results and conjectures that name it in `supports` and in `contradicts`, and the experiment it names.
- **What is known so far** on a problem is counted from the results and open conjectures that its page shows or that name it in `about`, by how they are known. The page of the problem has the table of them by setting.
- **What runs again** is the `experiment` of a statement on the problem: code in the repository that is run on every change.
- **The wiki's own work** on a problem is every original statement that names the problem in `about`. It is listed apart and marked as not peer reviewed.

A conjecture stops being open when a result settles it, and the wiki has to hold that result. The result names the conjecture in `implies` if it proves it, and either of the two names the other in `contradicts` if it refutes it. The conjecture then gets `status: proved` or `status: refuted`, and the list shows it under "Settled" with the result. The linter warns about a conjecture that is `proved` or `refuted` with no such result (`settled-without-result`).

### The body of a statement

The statement comes first, before any heading. It is the part that articles show. Sections follow:

- `## Proof` for a proved result. For a published result it may say where the source proves it and how.
- `## Derivation` for a heuristic result, and `## Method` for an empirical one.
- `## Remarks` for anything else: what the statement does not say, how conventions differ.

An original result must carry its support in full: a complete proof, the derivation, or a method detailed enough to repeat. An original empirical result also names an `experiment`, which the repository holds as code and CI runs again on every change; the page shows what it measured. A finding that cannot be rerun in this way is a conjecture. An original conjecture has a `## Evidence` section: what speaks for it, in enough detail to check, and how far that reaches.

```markdown
---
type: result
summary: With isotropic Gaussian inputs and a linear target, optimally tuned ridge regression never gets worse when a sample is added.
rigor: proved
kind: theorem
provenance: published
source: "[[nakkiran2021optimal]]"
locator: "Theorem 1"
review: draft
---

Let the inputs be [[isotropic Gaussian covariates]] ... Then for every $n$ ...

## Proof

In the source, by ...
```

### The words of the source

A statement that comes from a paper keeps the passage in which the paper states it. A reader compares the two without looking for the place, whoever checks the note starts from it, and `dlt verify` confirms that the paper has these words. The passage stands in a fenced block named `quote`, after the statement and before the first heading:

````markdown
Let the inputs be [[isotropic Gaussian covariates]] ... Then for every $n$ ...

```quote
Theorem 1. Suppose that ... Then for all $n$ ...
```

## Proof
````

- **Copied, not retold.** `dlt source <key>` prints the text of a cited paper as arXiv renders it, with each formula as LaTeX between dollar signs, or, for an article that a research site publishes itself, as its page shows it. Copy the passage from there, or from the paper itself.
- **The passage that states it.** The theorem, the definition, or the sentences that report the finding: between 8 and 200 words, not counting formulas. Write `[...]` for what you leave out. The parts on either side of it may come from different places of the paper, such as a theorem and the paragraph that fixes its setting, and each has at least four words.
- **In the paper's notation.** The statement above the quote is written in this wiki's notation, and the quote is not: it is the paper's. The linter does not hold a quote to the notation, and a formula in it that cannot be typeset is shown as it is written.
- **One block for each statement, and only where there is a `source`.** An original statement has none, and neither has an article.

The page of the statement, and every article that shows the statement, has the quote folded away under it, as "In the words of Belkin et al. 2019, Theorem 1".

`dlt verify "<name of the statement>"` reads the paper and looks for the quote in it; `dlt verify <key>` does so for every statement that quotes that paper. It compares the words outside formulas, whatever their case, the punctuation and the line breaks, and every word has to be the paper's: a quote in which one word differs can say the opposite. Formulas are not compared, so read them against the paper; a dollar sign that is not the mark of a formula is written `\$`. A quote that the paper does not have is an error, and the error names the nearest passage of the paper. The tool reads a paper from arXiv, and an article that Transformer Circuits, Anthropic's research pages, Goodfire and Distill publish on their own sites from the address in its note's `url`, where the note has no arXiv identifier. Where it can read neither, `verify` warns that the quote was not compared, and it is compared by hand.

A quote shows that the paper has these words. Whether the statement says what they say is for a reader to judge, and is what a check of the page compares (see [[Contributing]]).

A statement that is `source-checked` keeps the words it was compared with: the linter warns about one that has no `quote` block although its paper has an arXiv identifier.

Some statements have no one passage: a finding that the paper reports in a figure or a table, or over several sections. Such a statement has no quote, and its `locator` and its `Method` section say where the finding is. `dlt change` warns about a new statement that has no quote although the tool could read its paper, and the pull request says why.

## Links

Link to another note with a wikilink, as in `[[Double descent]]`. Matching ignores case, so `[[double descent]]` works in the middle of a sentence. A suffix written directly after the link becomes part of it, as in `[[kernel method]]s`. Use `[[Double descent|another text]]` to show different text.

To link to a section, copy its heading into the link, as in `[[Double descent#The phenomenon]]` or `[[#Embedding a statement|how to embed one]]` for a section of this note. A Markdown link like `[the list](#Two words)` prints as text because the address has a space. Write `[[#Two words|the list]]` instead. The linter warns about these spaces and about links to headings it cannot find in the note. If the site adds the section, check the link in the preview.

A paper has one note. Its `authors` are all the authors, in the paper's order, each with the name in full and written as on the author's other papers; the linter warns when one author seems to be written in two ways, and rejects a second note with the same arXiv identifier, DOI or title. The site lists all paper notes in a bibliography that can be searched and narrowed by year and topic, with an index of authors and a BibTeX file.

A link to a paper note is a citation. Written as `[[belkin2019reconciling]]`, it is displayed as "Belkin et al. 2019", and the paper is added to the page's reference list.

Properties that hold links are written as quoted wikilinks:

```yaml
home: "[[Generalization]]"
assumes: ["[[Proportional asymptotics]]", "[[Linear model with additive noise]]"]
```

External addresses use ordinary Markdown links. Do not use Markdown links between notes.

## Embedding a statement

An article shows a statement by embedding it on a line of its own:

```markdown
![[Asymptotic risk of minimum-norm least squares with isotropic features]]
```

The site puts the statement in a box with its kind (theorem, definition, empirical finding), its name, its source and its assumptions. Obsidian shows the note in place. The papers a statement cites are added to the reference list of every article that embeds it.

- Definitions, theorems, heuristic results, empirical findings and conjectures may not be written directly in an article. The linter rejects the callouts that used to hold them.
- Articles embed published statements only. An original statement is listed on the articles named in its `about` property, under "Research on this topic".
- A statement cannot embed another statement. It links to it.

## Callouts

Callouts are Obsidian's boxed blocks. Articles use them for everything that is not a statement.

```markdown
> [!intuition] Why the peak is at the threshold
> A square design matrix is almost singular.
```

| Callout | Use it for |
|---|---|
| `claim` | The idea of the page in one sentence, at the very top. |
| `intuition`, `example`, `note`, `warning` | Explanation. |
| `contested` | A summary of a disagreement in the literature. It must link to the papers or statements on each side. |
| `open` | An open question. |
| `proof` | A proof sketch inside an article. Write `[!proof]-` to fold it by default. |
| `notation` | The symbols the note declares. It holds nothing but entries of the form `- $symbol$ — what it stands for.` See below. |

## Mathematics

Inline mathematics goes between single dollar signs and displayed mathematics between double dollar signs. Formulas are compiled when the site is built, and a formula that does not compile fails the check. Use standard LaTeX only, with no custom macros, so that the same source renders in Obsidian.

### Symbols

Every symbol in a formula must have a declared meaning. The rules, and how a formula is read, are on the [[Notation]] page. In short:

- The notes in `notation/` declare the symbols of the whole wiki. Use them for what they stand for and for nothing else: a note cannot redeclare one.
- Any other symbol is declared in the note that introduces it, in a notation block:

```markdown
> [!notation]
> - $r$ — the signal strength: the norm $\lVert \beta \rVert$ of the coefficient vector.
```

- A note inherits the symbols declared by the statements it embeds and by the statements it depends on, so declare a symbol once, in the definition or assumption where it first appears. A symbol that the note declares itself has that meaning in its own text; where its text uses a symbol that two notes in its reach give different meanings, it declares which one it means.
- In a statement note, put the block directly after the statement. Articles that embed the statement show it without the block.
- Give each symbol an entry of its own. Two notes that do not build on each other may declare the same symbol if they give it the same meaning in the same words.
- A symbol may carry marks without a new declaration: a hat for a quantity computed from the sample, `^\star` for an optimum or the truth, a subscript for an index, `^{(l)}` for a layer. The [[Notation]] page lists them. A marked symbol can also be declared as a symbol of its own, as $\hat R$ and $f^\star$ are.
- When a source uses other symbols, translate them, and say so in the `Remarks` when a reader of the source could be confused. Quote the source's symbol as code, `` `N` ``, and not as a formula: it is not a symbol of the wiki.

The notes in `notation/` also list spellings the wiki does not use, such as `^T` for the transpose, which is written `^\top`, and `^*` for an optimum, which is written `^\star`.

## Figures

Images are stored in `assets/` inside the vault and embedded as `![[file.png|Description of the image]]`. An interactive figure is requested with a fenced block:

````markdown
```widget
id: double-descent-least-squares
caption: The risk of the [[minimum-norm least squares estimator]] against the number of parameters per sample. The dots are a simulation.
```
````

The block has two lines and nothing else.

- `id` names the figure. `dlt figures` lists the figures that exist, with their controls.
- `caption` is one line of Markdown. It says what the figure shows, and it links to the statements that the figure illustrates. Its links, citations and formulas are checked like those of any other text on the page.

The first figure in the text of a page is the picture of that page (see below), and the site shows it at the top of the page. It replaces any further block with a card: a small picture of the figure, its title and the first lines of the caption. Both open the figure on a page of its own. That page fills the window, with nothing to scroll to: the controls, the drawing, which the reader can move and zoom, and the caption. A sheet on it has the whole caption, how the figure is computed and its numbers as a table. Write the caption so that it can be read there, away from the article: name a statement with a link and not as "the theorem above", and put first what the figure shows. Obsidian shows the block as it is. A reader without scripts sees the figure as it was built.

A figure illustrates what the page already states with a source: the curve of a theorem, or a simulation of the model that the theorem is about. Its caption says exactly what was computed, and calls a simulation a simulation. A figure that shows something which no cited statement says is original research; it belongs with an original statement note and not in an article.

### A figure written as formulas

A statement whose claim is a formula can carry the figure of that formula itself, written in a fenced block named `figure` in the statement's note, usually after the statement and its `quote`. The block defines a figure like any other: it has a page of its own, with a slider for each control, and the reader moves and zooms the drawing. It needs no code.

````markdown
```figure
id: spiked-matrix-overlap
title: Squared overlap of the top eigenvector with the spike against the signal strength *β*
about: The limit of the theorem: the squared overlap is 1 − 1/β² above the threshold β = 1 and 0 below it, for β from 0 to 4.
x: signal strength *β* | 0 .. 4
y: squared overlap | 0 .. 1
control: s | noise level *σ* | 0.5 .. 2 step 0.1 | 1
let: b = x / s
series: limit | if(b > 1, 1 - 1/b^2, 0)
rule: x = s | the threshold
```
````

One `key: value` on each line:

- `id`, `title` and `about` as for every figure: the name in lower-case-with-hyphens, what is plotted, and how it is computed, in at least 120 characters, with the statement each formula comes from and the range it is drawn over. `*β*` sets a variable in italics.
- `x` and `y`: the title of the axis and its range, `low .. high`, with `| log` after it for a logarithmic scale. The figure opens on these ranges and computes its curves over the range of `x`.
- `control`: a slider, `name | label | low .. high step size | default`, or a choice among a few values, `name | label | 2, 4, 8 | 4`.
- `let`: a name for a formula, `name = formula`, which the formulas after it can use.
- `series`: a curve, `name | formula`, in `x`, the controls and the `let`s. Three series have a colour of their own; add `| grey` to one that is shown for comparison, and `| dots` to show dots at 21 points instead of a curve.
- `rule`: a straight line across the plot, `x = formula | label` or `y = formula | label`, in the controls.

A formula has numbers, the names above, `pi`, `e`, `nan` and `inf`, the operators `+ - * / ^`, the comparisons `< <= > >=` (1 where true, 0 where not), and the functions `sqrt`, `exp`, `ln`, `log10`, `abs`, `floor`, `min`, `max`, `tanh`, `sin`, `cos`, `atan`, `erf`, `gamma` (so that `gamma(n + 1)` is `n!`) and `if(condition, a, b)`. Two functions have a variable of their own: `sum(i, from, to, formula)` adds the formula over the whole numbers `i` from `from` to `to`, and `root(t, low, high, formula)` finds the `t` between `low` and `high` at which the formula is zero, so that a quantity defined by an equation, as many limits in random matrix theory are, can be drawn. The figure is computed again whenever a control moves, at 422 points of the axis: what depends only on the controls is computed once, and so are the parts of a sum's terms that depend only on its variable and the controls, but a `root` computes its formula a dozen times or so at every point. A root over a sum of a few hundred terms is about as much as a figure can redraw while the reader moves a slider. Where a formula is not a number, its curve has a gap. The formulas use the symbols of the statement, as in its text, and the block keeps them in the statement's note, where whoever checks the statement checks them too.

`dlt check` reads every block, and reports a mistake at its line: a name that the formula does not know, a range that is empty, a default outside its range, a figure none of whose curves has a value anywhere at the defaults. It warns about each series that shows nothing when the figure opens, because at the defaults of the controls it has no value within the axes anywhere: a figure opens on its defaults, and they are the picture that pages show of it. A control that holds a logarithm goes into a formula as a power, `10^name`. The figure is the picture of its note, and of every article that embeds the note and has no picture of its own. Another page shows it with a `widget` block, by its `id`, like any figure.

### A diagram

Most concepts have no curve: attention, the residual stream, the geometry of an implicit bias. Their picture is a diagram, a few shapes in a plane that show the idea, written in the same fenced block named `figure` with a `frame` line in place of axes. It goes in the note whose idea it shows, an article or a definition, usually after the lead paragraph. The site draws it once as a small picture, in the colours of the light and of the dark page, with no controls.

````markdown
```figure
id: minimum-norm-interpolant
title: From zero, gradient descent reaches the interpolant of least norm
about: A schematic in the plane of two weights of an overparameterized linear regression: the line holds every weight vector that fits the data, gradient descent from zero moves perpendicular to it and stops at its point nearest to zero, as the implicit-bias result states.
frame: -1.5 .. 10.5 | -1 .. 6.5
let: r = sqrt(2.2^2 + 4.4^2)
curve: -1.5 .. 4.92 | sqrt(r^2 - x^2) | | grey dashed
line: (-0.5, 5.75) (10.5, 0.25) | every *w* that fits the data | above
arrow: (0, 0) (2.2, 4.4) | gradient descent from 0 | right
dot: (0, 0) | 0 | grey below
dot: (2.2, 4.4) | *ŵ*, the least norm | second left
```
````

One `key: value` on each line, the shapes in the order in which they are drawn:

- `id`, `title` and `about` as for every figure. `about` says what the diagram shows and which notes it draws, in at least 80 characters.
- `frame`: the part of the plane that the picture shows, `x0 .. x1 | y0 .. y1`, with `y` upwards. A unit is as long across as up, so that a right angle looks like one. The frame is at most 1.25 and at least 0.2 times as high as it is wide.
- `let`: a name for a number, `name = formula`, which the lines after it can use.
- The shapes, each a point or points, a label and options. A point is `(x, y)`, two formulas of numbers and of the `let`s above it, so that a point can be computed, such as the foot of a perpendicular.
  - `dot: P | label`: a point.
  - `line: P P ... | label` and `arrow: P P ... | label`: a path through the points, the arrow with a head at its last.
  - `curve: x0 .. x1 | formula in x | label`: the graph of a function, cut where it leaves the frame or has no value.
  - `region: P P P ... | label`: a shaded polygon.
  - `box: P P | label`: a rectangle between two opposite corners, with its label inside.
  - `circle: P | radius | label`: a disc, with its label inside.
  - `text: P | words`: words alone.
- The options after the label: a colour, `grey`, `second` or `third` (the first colour is the default); `dashed`; and the side of the shape on which the label stands, `above`, `below`, `left`, `right` or `center`. The label of a dot, a line, an arrow or a curve stands above it unless an option says otherwise, and the label of a region, a box or a circle in its middle. A line's label stands off the line by as much as its slope needs. In a label, `*w*` sets a variable in italics, in the symbols of the notes the diagram draws.

A diagram shows one idea: it has at most 20 shapes, and usually fewer than ten. It names no colour of its own, so that it looks like every other figure of the site in either scheme. `dlt check` reads it, and reports at its line a point outside the frame, a formula that is not a number, a shape with the wrong number of points, and a label that runs out of the picture. It cannot see whether two labels cover each other: look at the picture before you propose it. A diagram draws what the notes it illustrates say, as every figure does; a picture of something that no note says is original research.

### The picture of a page

Every article has a picture: one figure that says at a glance what the page is about. The site shows it at the top of the box at the margin of the page, and in the preview that appears when a link to the page is pointed at.

- The picture is the first figure in the text of the page. Its `widget` block is written where the figure belongs in the argument, usually directly after the lead paragraph, and its caption is the caption of the picture.
- A page that shows no figure in its text names its picture with `image: double-descent-random-features` in the front matter. Statements and hubs may name one too. A page that names its picture keeps all of its figure blocks as cards in the text.
- A note that defines a figure in a `figure` block takes that figure, and an article that has no figure of its own takes the figure of the first statement it embeds that defines one.
- A statement that neither shows nor names nor defines a figure takes the first figure whose caption links to it: that is the figure which illustrates the statement.
- The linter warns about an article without a picture, unless it is a stub.

A picture is a figure of this wiki, as it is built with every control at its default. Do not copy a figure from a paper or from a website: draw what it shows.

A figure is a `figure` block in a note, of formulas or of the shapes of a diagram, or a small program in the crate `dlt-figures` where neither can say what it shows, such as a simulation. Either is drawn by the same code when the site is built and, compiled to WebAssembly, in the reader's browser when a control is moved. How to add a program is described in `AGENTS.md` under "Adding a figure".
