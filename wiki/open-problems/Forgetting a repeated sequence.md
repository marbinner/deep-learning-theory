---
type: open-problem
summary: "How does spacing repeated exposures change the amount of subsequent training needed to erase verbatim recall?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For a language model trained on a stream in which one sequence recurs at a fixed interval, how does the spacing of those recursions change the amount of subsequent training needed to erase the sequence's verbatim recall — and can the interval and the number of steps needed to erase be related by a statement that holds across schedules?

## The question

No paper states this question, so there is no conjecture to embed here. What the sources give are the two ends of it and nothing between them: that repeated sequences are memorized and partially forgotten during standard training, and that the amount of forgetting depends on how many steps separate the observations of the sequence — but no source varies the spacing of the repetitions itself, and none measures the amount of subsequent training needed to erase a repeated sequence.

The question is about verbatim recall in the sense the wiki means it: a string is [[Extractable memorization of a training sequence|extractable]] when a prompt that precedes it in the training data makes the model produce it word for word ([[carlini2022quantifying]], Definition 3.1). "Erasing" it means driving that recall down by further training; the sources that measure unlearning do so with gradient ascent or pruning after training, not by continued pretraining, so even the word "erase" is used loosely below.

What is missing for a precise statement is a protocol and a model. A protocol has to fix what "the amount of subsequent training needed to erase" means — a number of gradient steps, tokens, or epochs, measured against a stated recall criterion such as the exact-match length of [[huang2024demystifying]] — and a model has to say which function of the repetition interval predicts that number, with the corpus, the model and the optimizer held fixed except for the schedule of the repetitions.

## What is known

The partial results say that a repeated sequence is memorized more the more often it occurs, that standard training forgets it in proportion to the number of steps that separate its observations, and that a sequence revisited at a fixed interval cycles between learning and forgetting. None of them varies the spacing of the repetitions.

- Repetition drives memorization. In GPT-Neo models trained on [[The Pile]], the fraction of training sequences that are extractable grows log-linearly with the number of times the sequence occurs, from a few repetitions to hundreds ([[Repeated training strings are memorized more often]]); removing duplicates reduces memorization about tenfold ([[Deduplicating the training data reduces memorization]]). The sources vary the count of repetitions and the interval of a uniform schedule, and neither varies the evenness of the schedule.

![[Repeated training strings are memorized more often]]

- Forgetting grows with the number of intervening steps. On an MLP layer trained one sequence at a time by cross-entropy, [[Standard training forgets a memorized sequence in proportion to the intervening steps]] proves that after a gradient step on the memorized sequence and further gradient steps on sequences seen only once, the logit of the memorized sequence's next token falls by at least a rate times the number of those steps, the rate being the product of the learning rate, a floor on the similarity of the interfering sequences' activations and a softmax floor (the theorem's own symbols are in its note). The theorem bounds forgetting per intervening step: its bound covers the steps taken on other sequences, and the paper does not bound the logit at the recurrence itself.

![[Standard training forgets a memorized sequence in proportion to the intervening steps]]

- A sequence revisited at a fixed interval cycles. In TinyStories pretraining with a single sequence observed every 40 gradient steps, [[A repeated sequence revisited every forty steps cycles between learning and forgetting]] measures high-amplitude learning-forgetting cycles of the sequence's loss under standard training. The source presents the theorem above beside this measurement, as showing that forgetting grows with the number of intervening steps, and its MemSinks scheme — which redirects memorization into per-sequence sink neurons — damps the cycles.

![[A repeated sequence revisited every forty steps cycles between learning and forgetting]]

- Repetition frequency drives how much is memorized, at uniform spacing. When Pythia checkpoints continue pretraining on streams where injected sequences recur uniformly every interval, [[Uniformly repeated sequences are memorized by later pretraining checkpoints]] measures that later checkpoints reproduce longer spans of the in-domain injected sequences, at both frequencies tried (every 50K and 10K examples). The schedule is held uniform throughout: the source varies the interval, never its evenness.

![[Uniformly repeated sequences are memorized by later pretraining checkpoints]]

Within these sources, none of them varies the spacing of the repetitions: the theorem bounds the logit after a number of steps taken on other sequences and is never run at two spacings in the paper, the cycle measurement is at one interval only, and the frequency measurements hold the spacing uniform by construction. None of the sources measures a schedule that spreads the same number of repetitions unevenly — bursts of recurrences separated by long gaps — and so none of them answers the question.

## What a solution would have to show

A solution would have to turn the spacing of the repetitions into a prediction of the training needed to erase, in a setting where the spacing can be varied without changing what the model has to learn.

1. **A criterion for "erased".** A number has to be fixed before the measurement — the number of gradient steps, or of tokens, after the last observation of the sequence at which its recall falls below a stated threshold, read with a criterion like the exact-match length of [[huang2024demystifying]] or the extractability test of [[carlini2022quantifying]] — so that "the amount of training needed to erase" is one number per schedule and not a curve read by eye; the theorem of [[Standard training forgets a memorized sequence in proportion to the intervening steps]] bounds a logit, not a recall, and no source connects that bound to a recall criterion, so the criterion cannot be taken from it.
2. **A prediction from the spacing, not from the count.** The prediction must be a function of the schedule — the interval between recurrences, and their evenness — that is stated before the runs and checked against erasure steps measured in runs whose schedules differ in those statistics while the corpus, the model and the optimizer are held fixed. [[Repeated training strings are memorized more often]] varies the count of repetitions and [[Uniformly repeated sequences are memorized by later pretraining checkpoints]] varies the interval at uniform spacing; neither varies evenness, and neither measures erasure.
3. **A mechanism that composes through.** Any account has to say how the spacing enters the dynamics: [[Standard training forgets a memorized sequence in proportion to the intervening steps]] gives the decay per intervening step and [[A repeated sequence revisited every forty steps cycles between learning and forgetting]] measures the cycles the sequence's loss makes at each recurrence, but the two have never been run together at two spacings and compared, and the cycle amplitude at one interval is not a law at another.
4. **A scope.** The prediction is claimed for a named model and corpus. The sources above measure in stated settings — TinyStories at about 344M parameters and at the SmolLM 360M and 1.7B scale, Pythia 160m to 6.9b, and GPT-Neo 125M to 6B on the Pile — and the theorem is for an MLP layer with a frozen input projection; no source varies repetition schedules in a full-scale run, so the claim cannot yet be wider than those settings.

## Approaches tried

- **Measuring memorization against the number of repetitions** ([[carlini2022quantifying]], Section 4.2). The extractable fraction is measured in buckets of duplication count, from 2 to about 900 repetitions, on GPT-Neo models trained on the Pile, and the trend is log-linear. It went as far as the count: the paper measures the trend over buckets of duplication count and does not control or report the spacing of the duplicates in the Pile.
- **Proving forgetting per intervening step** ([[ghosal2025memorization]], Theorem H.2). The logit of a memorized sequence's next token is shown to fall linearly in the number of gradient steps taken on other sequences, at a rate set by their activation similarity. It went as far as a per-step law and an MLP-layer model with a frozen input projection; the paper does not run the theorem at two spacings, does not bound the logit at the recurrence itself, and its own experiments vary the number of repetitions, not their spacing.
- **Observing the learning-forgetting cycle at one interval** ([[ghosal2025memorization]], Section 5.4). A single sequence observed every 40 gradient steps is tracked through TinyStories pretraining, and the high-amplitude cycles of standard training are contrasted with the damped cycles of MemSinks. It went as far as one interval; the paper reports one loss trace per scheme and no second interval, and does not measure how much further training would erase the sequence.
- **Varying the repetition frequency at uniform spacing** ([[huang2024demystifying]], Sections 3 and 4.3). Injected sequences recur every 10K or 50K examples in continued pretraining of Pythia checkpoints, and the verbatim memorization length is measured at each. It went as far as the frequency of a uniform schedule; the evenness of the schedule is held fixed by construction, and none of the paper's runs measures how much further training would erase a memorized sequence.
- **Testing what unlearning removes** ([[huang2024demystifying]], Section 5.2; [[ghosal2025memorization]], Section 3). Gradient ascent, sparse fine-tuning and pruning are applied to a GPT-Neo 125M model with a memorized 50-token continuation ([[huang2024demystifying]], Section 5.2), where the recall is re-measured under position- and semantic-perturbed prompts and perturbed prefixes extract 10–15 more tokens than the trained prompt; pruning and integrated gradients are applied to models trained on TS-Repetition and TS-Canary ([[ghosal2025memorization]], Section 3), where the measure is the loss on the repeated sequences and removal of natural repeated sequences degrades the model more than removal of atypical canaries. These approaches remove or test memorization after training rather than during continued training, and none of them varies the spacing of the original repetitions.