---
type: paper
title: "Emergence in non-neural models: grokking modular arithmetic via average gradient outer product"
authors: [Neil Mallinar, Daniel Beaglehole, Libin Zhu, Adityanarayanan Radhakrishnan, Parthe Pandit, Mikhail Belkin]
year: 2024
venue: "arXiv preprint (accepted to the International Conference on Machine Learning (ICML) 2025; published in Proceedings of the 42nd International Conference on Machine Learning, PMLR 267:42834-42856, 2025)"
arxiv: "2407.20199"
summary: "Shows that a Recursive Feature Machine, a non-neural kernel machine, groks modular arithmetic: its test accuracy jumps sharply after a plateau while its features develop a block-circulant structure that is not low rank."
review: draft
---

## What it shows

- A Recursive Feature Machine with a quadratic or Gaussian kernel trained on modular addition, subtraction, multiplication and division (modulus $p=61$) exhibits grokking: the training loss is zero from the first iteration, the test accuracy stays near zero for the first several iterations, and then rises sharply to $100\%$ (Section 3, Fig. 2).
- The features of the final iteration, the square root of the average gradient outer product, have a block-circulant structure that matches the Fourier structure of the modular tasks (Observation 1, Fig. 3); for multiplication and division the blocks are circulant only after reordering by the discrete logarithm.
- The AGOP of a predictor recovers features that are not low rank: modular arithmetic depends on a full-rank structure, unlike the multi-index models for which the AGOP was first proposed as a dimension-reduction tool (Section 2).
- Argues against an account of grokking by a passage from a lazy to a rich regime: grokking in the Recursive Feature Machine is "entirely due to the gradual feature quality improvement", and in its neural networks the authors have "not observed significant evidence" of such a passage (Section 6).

## Limits

- The grokking here is of a kernel machine, not of a neural network; the paper's claim is that the mechanism (the AGOP) is the same, not that the two models train alike.
- The block-circulant structure is an observation of the final feature matrices, read off plots and summarized by a deviation metric; the paper states no theorem that training must find it.
- The experiments are at one modulus ($p=61$) on four tasks, with the kernel and bandwidth chosen per task family.
- The arXiv record lists the first author as "Neil Mallinar"; the PMLR record of the published version lists "Neil Rohit Mallinar" (https://proceedings.mlr.press/v267/mallinar25a.html). This note follows the arXiv author list, and the arXiv year.