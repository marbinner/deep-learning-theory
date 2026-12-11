---
type: paper
title: "Inference-Time Intervention: Eliciting Truthful Answers from a Language Model"
authors: [Kenneth Li, Oam Patel, Fernanda Viégas, Hanspeter Pfister, Martin Wattenberg]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2306.03341"
summary: Shifts the activations of a few attention heads along probe directions for truthfulness, raising the TruthfulQA score of Alpaca from 32.5% to 65.1%.
review: draft
---

## What it shows

- Defines Inference-Time Intervention (ITI): fit a linear probe for truthfulness on the activations of each attention head, rank the heads by validation accuracy, and during inference add the truthful direction of the head, scaled by a strength times the standard deviation of the head's activation, to the top few heads only.
- On TruthfulQA, ITI raises the true*informative score of Alpaca from 32.5% to 65.1% and of Vicuna from 51.5% to 74.0%, with the strength and the number of heads chosen on held-out questions.
- The score as a function of the intervention strength follows an inverted U: larger shifts raise truthfulness up to a point and then lower informativeness, because the model increasingly answers "I have no comment".
- Truthful directions are found from a few hundred labelled question-answer pairs; the paper reports that the direction changes little once the training set is large enough.
- With directions and hyperparameters learned on TruthfulQA, the intervention did not lower accuracy on Natural Questions, TriviaQA or MMLU.

## Limits

The paper is about the TruthfulQA notion of truth, avoiding common human misconceptions, and not about truth in general. The intervention is evaluated on LLaMA-7B, Alpaca and Vicuna. The authors say they make no claim about the mechanism by which the directions act, and that the directions may be correlated with truthfulness rather than causal; the choice of the mass-mean direction over the probe weight direction is empirical.
