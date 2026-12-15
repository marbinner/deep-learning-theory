---
type: paper
title: "Reverse Training to Nurse the Reversal Curse"
authors: [Olga Golovneva, Zeyuan Allen-Zhu, Jason Weston, Sainbayar Sukhbaatar]
year: 2024
venue: "Conference on Language Modeling (COLM 2024)"
arxiv: "2403.13799"
summary: Proposes reverse training — reversing tokens, words, entities or segments in training strings while preserving chosen substrings — which removes the reversal curse on symbolic tasks and lifts reverse factual accuracy in finetuning.
aliases: ["Golovneva et al. 2024"]
review: draft
---

## What it shows

- Proposes training on data whose order is reversed in one of four ways — token-preserving, word-preserving, entity-preserving, or by reversing random segments — and tests the effect on the reversal curse in controlled settings (Sections 3 and 4).
- On a symbolic reverse task in which a model is trained on forward pairs and tested on both directions, standard training gets 0.0% in both directions, while word-reversal training reaches 95.8% for two-word entities but 2.0% for five-word entities, and entity-preserving reversal reaches 100.0% at every length (Table 3, Section 3.1).
- Pretrains Llama-2 1.4B models compute- and data-matched with standard data and each of the reversal methods, and finds that reverse finetuning lifts reverse NameToDescription accuracy from 0% (standard finetuning) to close to 100% on a 7B model, while random-segment reversal is the only variant that solves reverse DescriptionToName, at about 70% (Sections 3.3 and 3.4, Table 6).
- Reports that on standard benchmarks the reverse-trained 1.4B model is 1.3 points above the data-matched standard model and 0.6 points below the compute-matched one, which saw twice the tokens, and that no reversal method impairs performance on forward tasks (Section 3.5, Tables 7 and 10).
- Observes in the introduction that many facts are mentioned rarely or only once because of Zipf's law, so a model trained on internet-scale text sees most facts in one order only (Section 1).

## Limits

The strongest results are on symbolic tasks and on finetuning after reversal training, not on large-scale pretraining from scratch. The models are Llama-2 at 1.4B and 7B, so the finding is about these scales and this family.