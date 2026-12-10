---
type: paper
title: "LoRA+: Efficient Low Rank Adaptation of Large Models"
authors: [Soufiane Hayou, Nikhil Ghosh, Bin Yu]
year: 2024
venue: "International Conference on Machine Learning (ICML 2024)"
arxiv: "2402.12354"
review: draft
summary: Shows that standard low-rank adaptation with one learning rate for both adapter matrices is inefficient in the infinite-width limit, and that a much larger learning rate for the second matrix fixes it.
---

## What it shows

- Analyses a linear toy model of low-rank adaptation, in which the prediction is the pretrained linear map plus the outer product of a scalar and a vector, trained by gradient descent on one sample. With either of the two stable initializations (one factor zero, the other of the scaling that keeps the output finite), and a learning rate that scales as a power of the width, it is impossible for both factors to contribute an order-one change to the output at any step; the paper calls this inefficient (Proposition 1).
- Proves that with the learning rate of the vector factor scaling as the inverse of the width and the learning rate of the scalar factor of order one, both factors contribute an order-one change to the output at every step after the first (Proposition 2).
- Extends the analysis to general architectures in the infinite-width limit and states informally that with Adam it is impossible to achieve efficiency when both adapter matrices use the same learning rate, while it is achieved when the learning rate of `A` scales as the inverse of the width and that of `B` is of order one (Theorem 1). The paper describes the results of this section as being of physics-level rigor, omitting technical assumptions (Section 4).
- Proposes **LoRA+**, which fixes a ratio between the learning rates of `B` and `A` and tunes only one of them, and reports improvements of 1% to 2% in performance and up to about twice the finetuning speed at the same computational cost on GLUE tasks with RoBERTa and GPT-2 and on Llama (Section 5).
- Reports that the best learning rates in its toy experiment lie near the edge of stability and that the best combinations have the learning rate of `b` much larger than that of `a` (Section 3.2, Figure 2).

## Limits

The exact propositions are about a linear model with one sample, rank one and gradient descent; the extension to general networks and Adam is informal and of physics-level rigor, and the paper says it does not give a precise value for the ratio between the two learning rates (Section 4). The rank is held fixed and the width is taken to infinity. The experiments are on the models and tasks the paper chose, and the reported gains are averages over them. The paper does not prove that a larger learning rate for `B` is optimal at finite width.
