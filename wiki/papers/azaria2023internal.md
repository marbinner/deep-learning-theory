---
type: paper
title: "The Internal State of an LLM Knows When It's Lying"
authors: [Amos Azaria, Tom Mitchell]
year: 2023
venue: "Findings of the Association for Computational Linguistics: EMNLP 2023"
arxiv: "2304.13734"
summary: Trains a classifier (SAPLMA) on hidden-layer activations of OPT-6.7b and Llama-2-7b to label sentences true or false, reaching 71% to 83% average accuracy on held-out topics, well above few-shot prompting and sentence probability.
aliases: ["Azaria and Mitchell 2023", "SAPLMA"]
review: draft
---

## What it shows

- Hypothesizes that the truth or falsehood of a statement is represented in, and therefore extractable from, the LLM's internal state, and that this is distinct from the probability the LLM assigns to the sentence, which depends on sentence length and word frequency (Section 1).
- Builds a true-false dataset of 6,084 statements over six topics (Cities, Inventions, Chemical Elements, Animals, Companies, Scientific Facts) with labels from structured tables and, for Scientific Facts, from ChatGPT with human verification (Section 3).
- Trains SAPLMA, a feedforward classifier with three hidden layers (256, 128, 64), on the hidden activations of five layers of OPT-6.7b and Llama-2-7b (last, 28th, 24th, 20th and 16th), trained on five topics and tested on the held-out sixth, three runs per topic (Sections 4, 5).
- Reports average accuracy of labeling statements true versus false of 71% to 83% depending on the base model and layer, against at most 56% for few-shot prompting (for OPT-6.7b) and weaker results for a BERT-embedding baseline and sentence probability (Sections 5, 7).
- Gives examples in which sentence probability tracks surface form — length and word frequency — while SAPLMA stays correct, and states that probability alone cannot decide the truth of a sentence (Section 6, Table 5).
- Notes as related work that instead of asking the same query repeatedly, one can ask the LLM to rephrase a query without changing its meaning and ask each rephrased question (Section 2); the paper does not test this.

## Limits

The paper tests statement-level truth values of generated sentences, not answers to questions, and not whether a wrong answer could be corrected. Training and testing split by topic, not by entity within a topic, and the classifier is a shallow feedforward network trained per layer. The paper says its activations are collected for sentences generated separately, and that in longer responses they would have to be decoupled over time (Section 8). It reports no calibration and no experiment with rephrased queries.