---
type: paper
title: "Predicting the Emergence of Induction Heads in Language Model Pretraining"
authors: [Tatsuya Aoyama, Ethan Gotlieb Wilcox, Nathan Schneider]
year: 2026
venue: "International Conference on Machine Learning (ICML) 2026"
arxiv: "2511.16893"
summary: "Fits a power law in batch size and context length to the update at which induction heads form in language models, and maps the frequency and reliability of repeated bigrams at which they form at all."
review: draft
---

## What it shows

- Reads the formation point of induction heads from the prefix-matching score: a curve of three straight segments is fitted to the best score over training, and its first knot is the formation point (Section 5 and Appendix C.1).
- Fits the number of updates at that point, over 35 models from 50 million to 7 billion parameters, by a power law in batch size and context length. Model size adds nothing significant to the fit (Section 6.1, Appendix C).
- Shows that changing the share of text chunks with a repeated bigram changes how fast the score rises after the formation point, and not the point itself (Section 5.2).
- Trains 60 small models on data with a prescribed frequency and reliability of bigram repetitions, and finds a boundary between data on which the heads form and data on which they do not (Section 7).
- Finds in synthetic Markov data that high frequency and reliability with a dependence between neighbouring tokens suffices, and that categories and a Zipfian marginal matter only near the boundary (Section 8).

## Limits

- The law is a regression on trained models, not a derivation. It is fitted in a range where larger contexts give earlier formation in updates; the authors see signs of a reversal at large contexts and say that the law may describe only one regime (Appendix J).
- The boundary in frequency and reliability is about whether heads form by the end of training. The formation point is not modelled as a function of these two quantities.
- The models trained for the study have at most 350 million parameters, and the larger ones are public checkpoints of one family (Section 10.4).
