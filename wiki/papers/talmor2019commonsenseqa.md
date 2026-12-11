---
type: paper
title: "CommonsenseQA: A Question Answering Challenge Targeting Commonsense Knowledge"
authors: [Alon Talmor, Jonathan Herzig, Nicholas Lourie, Jonathan Berant]
year: 2019
venue: "Proceedings of the 2019 Conference of the North American Chapter of the Association for Computational Linguistics: Human Language Technologies, Volume 1 (Long and Short Papers) (NAACL 2019)"
arxiv: "1811.00937"
doi: 10.18653/v1/N19-1421
summary: "Introduces CommonsenseQA, a set of 12,247 five-option multiple-choice questions built from ConceptNet relations by crowdsourcing, on which the paper's best baseline (fine-tuned BERT-large) reaches 55.9% accuracy against 88.9% for humans."
review: draft
---

## What it shows

- CommonsenseQA is a dataset of 12,247 multiple-choice questions of commonsense knowledge, built from ConceptNet: crowd-workers author questions that mention a source concept and discriminate between three target concepts that share one relation to it, and each question carries five candidate answers, one correct and four distractors (Abstract, Sections 1 and 3).
- Questions often require background knowledge that is trivial to humans but is seldom explicitly reported on the web due to reporting bias, so that they have a different nature compared to prior QA benchmarks, where questions are authored given an input text (Section 1); the paper's stated goal was questions that can be easily answered by humans without context and require commonsense knowledge (Section 3).
- Fine-tuning BERT-large on CommonsenseQA reaches 55.9% accuracy on the random split (63.6% on the question-concept split), against 88.9% for humans taking a majority vote; the untrained models perform above random but stay low, and BiDAF++, the reading-comprehension baseline with web snippets, reaches only 32.0% on the random split (Table 5).
- In a SANITY mode that replaces the hard distractors with random ConceptNet distractors, models trained on CommonsenseQA reach about 92% accuracy (BERT-large), showing that selecting difficult distractors is crucial (Section 6).
- A learning-curve extrapolation puts BERT-large at roughly 75% accuracy if trained on 100k examples, still below human performance (Section 6).

## Limits

The paper reports its own analysis of the failures of its strongest baseline: BERT-large does worse on examples that need negation or antonym understanding (42.8%), factoid knowledge (38.4%), a correct answer of finer granularity than a distractor (35.4%), or a conjunction of conditions where a distractor meets only one of them (23.8%) (Table 6). The human accuracy is measured on 100 sampled questions with five workers each, without a qualification test (Section 6).
