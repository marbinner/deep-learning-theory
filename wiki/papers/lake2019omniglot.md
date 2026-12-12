---
type: paper
title: "The Omniglot Challenge: A 3-Year Progress Report"
authors: [Brenden M. Lake, Ruslan Salakhutdinov, Joshua B. Tenenbaum]
year: 2019
venue: "Current Opinion in Behavioral Sciences (in press)"
arxiv: "1902.03477"
summary: "Reviews three years of work on the Omniglot dataset and its five challenge tasks: one-shot classification has progressed with new, easier splits, while the other four tasks remain far from human-like concept learning."
review: draft
---

## What it shows

- Describes the Omniglot dataset as handwritten characters from 50 different alphabets ([[lake2015human]]), developed to study one-shot learning, the ability to learn a new concept from a single example (Introduction).
- Reviews the five challenge tasks with Table 1: the original one-shot classification task (964 background characters spanning 30 alphabets; BPL 3.3% errors against 4.5% for people, 13.5% for a ConvNet, 8.0% for a deep Siamese ConvNet) and augmented, between-alphabet and minimal variants of it.
- Reports that the best neural network on the minimal split reaches 23.2% errors against 4.2% for BPL, and that on the four generative tasks BPL's identification levels (52%, 59%, 49%, 51% on visual Turing tests) remain near the 50% chance level of human judges.
- Concludes that recent approaches are still far from human-like concept learning on Omniglot, a challenge that requires performing many tasks with a single model (Conclusions).

## Limits

- A progress report, not new experiments: the results it reviews are those of Lake et al. (2015) and of papers it cites.
- Its Table 1 numbers are the source's summaries of other papers' results, not numbers it measured itself.