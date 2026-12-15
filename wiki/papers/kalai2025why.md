---
type: paper
title: "Why Language Models Hallucinate"
authors: ["Adam Tauman Kalai", "Ofir Nachum", "Santosh S. Vempala", "Edwin Zhang"]
year: 2025
venue: "arXiv preprint (published in Nature 653, 1047–1051 (2026) as 'Evaluating large language models for accuracy incentivizes hallucinations', doi:10.1038/s41586-026-10549-w)"
arxiv: "2509.04664"
summary: Reduces the error rate of a language model to a binary validity-classification error, recovers the monofact bound of Kalai and Vempala 2024 with prompts and abstentions, and argues that binary grading rewards guessing.
review: draft
---

This is the preprint of the Nature paper "Evaluating large language models for accuracy incentivizes hallucinations" (Kalai, Nachum, Vempala, Zhang, Nature 653, 1047-1051 (2026), doi:10.1038/s41586-026-10549-w), which carries a different title; the note's identifier is the preprint's, the quotes and the section numbers of this note are those of the arXiv text, and the published version has material the preprint does not (a case study of frontier models under open rubrics and extended-data tables of the meta-evaluation and of the case study), which this note does not cover.

## What it shows

> [!notation]
> - $\mathrm{num}$ — the number of training examples of the source, written `N` there; the wiki's `N` names another quantity.
> - $C$ — the number of choices of a multiple-choice prompt; the source writes it `C = min_c |E_c| + 1`, its `E_c` the erroneous responses of the prompt `c`.
> - $c$ — a prompt of the source; the source writes it `c`.
> - $\mathcal{E}_c$ — the set of erroneous responses of the prompt $c$; the source writes it `E_c`.
> - $\mathrm{sr}$ — the singleton rate of Theorem 2 of the source, the fraction of training prompts that appear exactly once without abstention; the source writes it `sr`.

- **A reduction to binary classification** (Section 3.1, Corollary 1; Section 3.2, Theorem 1): for any training distribution in which every training example is a valid response — the source's noiseless condition $p(\mathcal{E})=0$ — and any base model, the generation error rate is at least twice the misclassification rate of the Is-It-Valid classifier that thresholds the model's probability at the reciprocal of $\min_c|\mathcal{E}_c|$, the smallest number of erroneous responses over prompts, minus a size term — the largest number of valid responses over the smallest number of erroneous responses — and a one-threshold calibration gap; the paper argues that local optimization of the cross-entropy loss keeps that gap small.
- **A bound for arbitrary facts with prompts and abstentions** (Section 3.3.1, Definition 1, Definition 2 and Theorem 2): in the Arbitrary Facts model, where one answer per prompt is chosen uniformly at random, any algorithm's error rate is at least the singleton rate — the fraction of training prompts that appear exactly once with an answer — minus a term of order $1/\sqrt{\mathrm{num}}$ and the calibration gap, with probability at least $99\%$; and there is an efficient algorithm that is perfectly calibrated and stays below the singleton rate by a term of order $\mathrm{sr}$ over the largest number of erroneous responses of a prompt and a term of order $1/\sqrt{\mathrm{num}}$. The paper says this recovers and strengthens [[kalai2024calibrated]].
- **Bounds for poor models and for pure multiple choice** (Theorem 3 and Corollary 2): for multiple-choice prompts with one valid response, the error rate is at least $2(1-1/C)$ times the best misclassification rate over thresholded-model classifiers, where $C$ is the number of choices; in the paper's two-prompt construction with a uniform prompt distribution, a trigram model therefore errs at rate at least $1/2$.
- **Why guessing survives post-training** (Section 4, Observation 1): under any binary grading, abstention is never optimal for any belief about the correct answer, so an evaluation that gives no credit to IDK rewards guessing; the paper's meta-evaluation (Table 2) finds that most popular benchmarks grade binary. It proposes explicit confidence targets in the instructions.
- **The limits** (Section 5): the analysis considers plausible strings only, the examples are oriented towards a single factual question, and search or reasoning is no panacea because Observation 1 holds for models with retrieval.

## Limits

- The Arbitrary Facts model chooses each correct answer uniformly at random and independently across prompts, which the paper itself motivates with birthdays; facts with learnable structure fall under the poor-model or GIGO factors of Section 3.4, not under Theorem 2.
- The singleton rate counts prompts, not fact types, and the bound holds for unconditional and prompted generation alike, with IDK responses in the training data.
- The paper is a preprint of September 2025, published in Nature in April 2026 under a different title (above); its claims about benchmarks and about post-training are arguments and a meta-evaluation, not theorems about trained models.
