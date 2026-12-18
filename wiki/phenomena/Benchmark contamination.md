---
type: phenomenon
summary: "Test items that were part of the training data raise the measured ability of a model."
home: "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> When the items of an evaluation benchmark were in the model's training data, the model's score on that benchmark rises above what it measures.

**Benchmark contamination** is the inclusion of evaluation data in the training data of a model, so that its score on the benchmark no longer measures ability on data it has not seen. The concern is as old as pre-trained language models ([[jiang2024investigating]], Section 1); the first overlap measurement this page cites is [[radford2021learning]], which found a median overlap of 2.2% between its web-scale training corpus and its evaluation datasets and reported that contamination shifted accuracy by rarely more than 0.1%, though it names the worst case — a complete copy of an evaluation dataset in the training data — as invalidating the evaluation. The reports of later models divide their evaluation data into clean and contaminated categories and take similar scores as showing the model is insusceptible to contamination ([[jiang2024investigating]], Section 1). What is measured rather than argued: deliberately adding evaluation data to a pre-training corpus raises the benchmark scores ([[jiang2024investigating]]), models score above a majority baseline more often on datasets released before their training-data cutoff than after ([[li2024task]]), and splitting a benchmark by overlap does not reveal the contamination that a controlled experiment has just created ([[jiang2024investigating]]).

This page reports what was measured — by deliberate injection into the training corpus of small models pre-trained from scratch, by chronological comparison on released models, and by overlap analysis on one web-scale model — and not the size of the effect on the large released models whose corpora are not public.

## The phenomenon

The cleanest measurement controls the training data itself. GPT-2-small was pre-trained from scratch, three seeds each, on a corpus of 3.3B subsampled Pile tokens, once clean and once with the input texts of four benchmarks added, and once with the prompts and ground-truth answers added with them.

![[Adding benchmark text and answers to the pre-training corpus raises measured performance]]

Contamination raised the scores of the four main benchmarks it was measured on, though a few CNN/DailyMail metrics fell under text contamination and one dataset (AG News, Appendix C) shows no significant gain; adding the answers with the questions raised them further on SQuAD and on summarization, the tasks that follow instructions, while on SST-2 the answers added less than the text alone. The effect of ground-truth contamination persists at 774M parameters on a larger corpus ([[jiang2024investigating]], Section 4.4).

The same study asks what happens when the evaluation data appear many times rather than once, and finds the gain is not monotone in the repetition.

![[Repeating benchmark items in the pre-training corpus raises scores only to a point]]

Performance rises to about ten repetitions of the evaluation data and then falls, below the level of the clean corpus at twenty on some tasks — a shape the source does not claim universally, and reports one dataset where injection does not significantly enhance performance.

For released models, whose training corpora are not public, the measurement is chronological. A dataset released before the model's training-data collection date could have been in its training data; one released after could not.

![[Language models beat the majority baseline on pre-cutoff classification tasks]]

Twelve language models beat the majority baseline more often on pre-cutoff datasets than on post-cutoff ones, in zero-shot and few-shot settings alike; [[li2024task]] reads this as indicating the possibility of task contamination for both the open LLMs and the GPT-3 series — task training examples in the training data, which would make the evaluation no longer zero- or few-shot. On Spider, where membership can be checked by exact match, the number of matched generations across GPT-3 versions correlates with execution accuracy — the paper reports the correlation as $R = 0.88$ in its text and $R^{2}=0.88$ in the caption of Figure 6 — which the authors read as evidence that the rise of the series is contamination.

## The smallest model that shows it

The controlled experiments are the smallest setting that shows the effect: GPT-2-small, 124M parameters, pre-trained from scratch on a subsampled Pile corpus of 3.3B tokens, with the contamination injected once into that corpus. The clean corpus and the contaminated corpus differ only in the injected benchmark text, prompt and answer, and the contaminated model scores higher on the benchmark (Section 4.1). There is no theory of why the score rises with injection in this setting; the paper measures and reports.

## Explanations

No paper here derives the rise from a model of learning. What the sources offer is what contamination does to the measurement rather than why the score rises: the models whose scores contamination raised "are not immune to contamination in the pre-training corpus", and the categorical evaluations that argue otherwise "may be insufficient to conclude that models are insusceptible" ([[jiang2024investigating]], Section 4.5). The paper also names the two channels through which evaluation data enter a corpus — its input text, and its prompts and ground-truth answers — and finds the second channel generally the stronger one on tasks that follow instructions. The paper says the fall at high repetition follows from over-repetition, that the threshold may relate to the model and corpus size and needs more investigation; it offers no mechanism for why the score rises with injection.

## How robust is it?

The effect of injection survives a change of model size (124M to 774M) and of corpus (3.3B to 19.8B tokens) within the range the source studies. Its limits are the source's own: the models are small, the benchmarks were chosen because they are easy enough for GPT-2 ("the more difficult datasets are likely too challenging for GPT-2 series models", Section 3.2 of the source), the U-shape in repetition does not hold for every dataset — on AG News injection does not significantly enhance performance — and the chronological analysis of released models has high recall and low precision by the authors' own account: a rise over time could have another cause, and a post-cutoff dataset can still be in the training data in effect, as the paper's example of FOMC shows.

On the detection side the paper finds the definitions insufficient: filtering out the documents the n-gram definitions flag does not lower the scores, in the instances where more than 30% of tokens are removed ([[jiang2024investigating]], Section 4.3), which the paper reads as the definitions misidentifying contamination. And the evaluation-level split, the standard way model reports argue contamination away,

![[Splitting a benchmark into clean and overlapping parts does not show contamination]]

shows no separation between the clean and the overlapping category even in a setting where contamination demonstrably raised the scores. Mitigations — private benchmarks and dynamically updated benchmarks such as [[LiveCodeBench]] and the competitions of [[balunovic2025matharena]] — hold the test data out of the corpus of the models evaluated on them, but the survey notes that new data is only uncontaminated until a future LLM absorbs it ([[xu2024survey]], Section 4.1); it calls this secondary contamination (Section 4) and calls full removal of the risk impracticable (Section 5).

## What is not understood

Why the score rises is not answered by any of these papers: the effect is measured, not derived. How much of the gap between a released model's score and its uncontaminated score is contamination is not known for any large model, since their corpora are not public; [[li2024task]] says of its own correlation that it cannot determine the extent of the effect. What counts as contamination is unresolved: the n-gram definitions used by model reports can miss paraphrases and can flag text that is not contamination ([[jiang2024investigating]], Section 2), and the injection experiments show that the answers in the corpus matter more than the questions on the tasks that follow instructions, and less on SST-2. New evaluation data are only uncontaminated until a future LLM absorbs them ([[xu2024survey]], Section 4.1).
