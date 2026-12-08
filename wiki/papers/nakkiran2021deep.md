---
type: paper
title: "Deep double descent: where bigger models and more data hurt"
authors: [Preetum Nakkiran, Gal Kaplun, Yamini Bansal, Tristan Yang, Boaz Barak, Ilya Sutskever]
year: 2021
venue: "Journal of Statistical Mechanics: Theory and Experiment 2021(12), 124003"
arxiv: "1912.02292"
doi: 10.1088/1742-5468/ac3a74
summary: Shows double descent in modern deep networks as a function of model size, training epochs and sample size, and proposes effective model complexity to unify the three.
review: draft
---

## What it shows

- A variety of modern deep learning tasks exhibit [[double descent]] as model size increases: performance first gets worse and then gets better.
- The same happens as a function of the number of training epochs.
- Defines the *effective model complexity* of a training procedure and conjectures a generalized double descent with respect to it.
- Identifies regimes in which increasing the number of training samples, even by a factor of four, hurts test performance.

## Limits

The unifying statement is a conjecture supported by experiments, not a theorem. The arXiv preprint dates from 2019.
