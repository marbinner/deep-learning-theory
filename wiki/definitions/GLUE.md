---
type: definition
kind: object
family: benchmark
aliases: [General Language Understanding Evaluation]
summary: "The General Language Understanding Evaluation benchmark: nine English sentence and sentence-pair natural-language-understanding tasks scored through an online leaderboard, with a hand-written diagnostic set."
source: "[[wang2018glue]]"
locator: "Abstract; Sections 1, 3 and 3.4; Table 1"
measures: "How well a model performs across a diverse set of English natural-language-understanding tasks at once, and so whether it shares general linguistic knowledge across tasks: by including tasks with limited training data, the paper designs the suite to favour and encourage models that share such knowledge."
domain: [language, reasoning, knowledge]
metric: "Each task has its own metric — Matthews correlation for CoLA, accuracy for SST-2, QNLI, RTE, WNLI and MNLI (matched and mismatched), accuracy and F1 for MRPC and QQP, and Pearson and Spearman correlation for STS-B — and the overall score is the macro-average of the per-task scores, with an unweighted average of a task's two metrics."
items: 9
review: draft
---

**GLUE** (General Language Understanding Evaluation) is a benchmark of nine English sentence and sentence-pair natural-language-understanding tasks built from existing annotated datasets, together with an online platform that scores submissions on held-out test data and a hand-written diagnostic set of natural-language-inference pairs tagged by linguistic phenomenon ([[wang2018glue]], Abstract and Section 1). The nine tasks are CoLA (acceptability), SST-2 (sentiment), MRPC (paraphrase), STS-B (sentence similarity), QQP (paraphrase), MNLI (inference), QNLI (question-answering inference), RTE (inference) and WNLI (coreference as inference); all are classification except STS-B, which is a regression, MNLI has three classes and the other classification tasks have two, and four of the test sets have labels that have never been made public ([[wang2018glue]], Section 3 and Table 1). A submission is scored task by task, and its overall score is the macro-average of the per-task scores, with an unweighted average of the two metrics of a task that has two ([[wang2018glue]], Section 3.4). The tasks with limited training data are included on purpose, and the paper designs the benchmark so that good performance should require a model to share substantial knowledge across all tasks while still keeping some task-specific components ([[wang2018glue]], Section 3). The diagnostic set is an analysis tool rather than part of the leaderboard score: its examples are tagged by phenomenon and are not meant to be compared across categories ([[wang2018glue]], Section 4).

```quote
To facilitate research in this direction, we present the General Language Understanding Evaluation (GLUE) benchmark: a collection of NLU tasks including question answering, sentiment analysis, and textual entailment, and an associated online platform for model evaluation, comparison, and analysis. [...] GLUE also includes a hand-crafted diagnostic test suite that enables detailed linguistic analysis of models. [...] GLUE is centered on nine English sentence understanding tasks, which cover a broad range of domains, data quantities, and difficulties.
```

## Remarks

- None of the datasets in the benchmark was created for it: the paper builds the nine tasks from existing annotated datasets that the field already used (Section 1).
- Four of the nine test sets have private labels; the website scores submissions and limits users to two submissions per day to avoid overfitting to the private test data (Section 3.4, Appendix C).
- The diagnostic set is separate from the nine-task leaderboard and is scored with a three-class correlation coefficient that the paper writes `R3` (Section 4).
