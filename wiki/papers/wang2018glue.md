---
type: paper
title: "GLUE: A Multi-Task Benchmark and Analysis Platform for Natural Language Understanding"
authors: [Alex Wang, Amanpreet Singh, Julian Michael, Felix Hill, Omer Levy, Samuel R. Bowman]
year: 2019
venue: "International Conference on Learning Representations (ICLR 2019)"
arxiv: "1804.07461"
review: draft
summary: "Introduces GLUE, a benchmark of nine English sentence and sentence-pair natural-language-understanding tasks with an online leaderboard and a hand-written diagnostic set, and finds that solving it is beyond its baselines."
---

## What it shows

- Introduces the General Language Understanding Evaluation (GLUE) benchmark: nine English sentence and sentence-pair natural-language-understanding (NLU) tasks built from existing annotated datasets, an online platform that scores submissions on held-out test data, and a hand-written diagnostic set of natural-language-inference pairs tagged by linguistic phenomenon (Abstract, Section 1).
- The nine tasks are CoLA (acceptability), SST-2 (sentiment), MRPC (paraphrase), STS-B (sentence similarity), QQP (paraphrase), MNLI (inference), QNLI (question-answering inference), RTE (inference) and WNLI (coreference as inference). All are single-sentence or sentence-pair classification except STS-B, which is a regression; MNLI has three classes and the other classification tasks have two (Section 3, Table 1).
- Four of the test sets have labels that have never been made public, and submissions are scored on the website; the overall score is the macro-average of the per-task scores, and a task with two metrics contributes their unweighted average (Section 3.4, Table 1).
- The diagnostic set has 1,100 labelled examples (550 sentence pairs, each labelled in both directions), 42% entailment, 35% neutral and 23% contradiction, scored with a three-class correlation coefficient (the paper writes `R3`); six annotators reached an average score of 0.80 (Section 4).
- Evaluates BiLSTM sentence encoders with GloVe, ELMo and CoVe, with and without an attention mechanism, trained on one task and on all tasks. Multi-task training gives better overall scores than single-task training among the models that use attention or ELMo, and ELMo helps consistently; the best baseline, multi-task with attention and ELMo, reaches an average of 70.0 (Section 6, Table 4).
- Reports that no baseline exceeds most-frequent-class guessing on WNLI (65.1), and that the best aggregate score still leaves room for improvement, so the paper concludes that solving GLUE is beyond the capabilities of the models and methods it evaluates (Section 6).
- On the diagnostic set the highest total score is 28 out of 100, and the multi-task models are almost always worse than their single-task counterparts; most models handle universal quantification relatively well and lexical cues often give a good signal on morphological negation, while double negation is especially difficult for the GLUE-trained models that use only GloVe embeddings, ameliorated by ELMo and to some degree CoVe; models with attention tend to struggle with downward monotonicity, and restrictivity is especially difficult for almost all models (Section 7, Table 5).

## Limits

The paper states that the diagnostic examples are hand-picked for particular phenomena and that the NLI task has no natural input distribution, so performance on the diagnostic set is meant for error analysis and model comparison, not as a measure of downstream generalization, and scores should be compared between models on one category and not between categories (Section 4). The baseline results are from the paper's own BiLSTM models and a few pre-trained sentence encoders, and the paper says its best aggregate score still leaves room for improvement (Section 6). Table 4 reports the scores of those baselines on the test sets, including the four with private labels; Table 6 reports development-set scores and Table 5 the diagnostic set; the paper reports no results from systems beyond them.
