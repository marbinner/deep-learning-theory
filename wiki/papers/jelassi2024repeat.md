---
type: paper
title: "Repeat After Me: Transformers are Better than State Space Models at Copying"
authors: [Samy Jelassi, David Brandfonbrener, Sham M. Kakade, Eran Malach]
year: 2024
venue: "International Conference on Machine Learning (ICML) 2024"
arxiv: "2402.01032"
summary: Proves that a depth-2 transformer copies strings exponentially longer than its size while any generalized state space model fails beyond the number of bits in its state, and finds the same gap in trained and pretrained models.
review: draft
---

## What it shows

- A depth-2 transformer whose dimension grows with the length of an n-gram and the logarithm of the alphabet size copies strings of length exponential in the n-gram length, with error below the probability of a repeated n-gram (Theorem 2.3); for the uniform copy distribution the error falls below any target with a dimension logarithmic in the length (Corollary 2.5).
- Any generalized state space model whose state space has a fixed size has copy error greater than one minus the ratio of that size to the number of strings of the given length (Theorem 2.7), so one whose state holds fewer bits than the string has error above one half (Corollary 2.8).
- In experiments with about 160 million parameters, transformers need roughly 100 times fewer samples than the best state space models to learn the copy task (Section 3.2), and a transformer trained on strings of length at most 50 generalizes to length 1000 while the state space models drop to zero almost immediately (Section 3.3).
- Pretrained Pythia transformers outperform Mamba models of similar size at copying natural-language strings, shuffled strings and phone-book lookup, and their accuracy decays more slowly with the length of a SQuAD paragraph (Section 4).

## Limits

- The lower bound is on the input-dependent memory of the state space model and leaves the number of parameters and the run time of the state update unconstrained (Remark 2.1).
- The transformer construction uses a hard version of ALiBi, a positional encoding chosen for the proof, and it assumes exact copying is possible only when no n-gram repeats (Definition 2.2).
- The experiments train models from scratch on synthetic copy tasks and evaluate pretrained models 1-shot without finetuning; the paper does not claim that the gap persists for every task or every training budget.
