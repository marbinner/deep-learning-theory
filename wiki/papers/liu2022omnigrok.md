---
type: paper
title: "Omnigrok: Grokking Beyond Algorithmic Data"
authors: [Ziming Liu, Eric J. Michaud, Max Tegmark]
year: 2022
venue: ICLR 2023
arxiv: "2210.01117"
summary: Attributes grokking to a mismatch between training and test loss as functions of the weight norm, and induces or removes it by changing the initial norm.
review: draft
---

## What it shows

- Minimizes the training loss at each fixed weight norm and plots both losses against the norm. The training loss has the shape of an L and the test loss the shape of a U, and the paper names their mismatch as the cause of grokking: [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]] (Section 2).
- Derives from this picture, for a norm that weight decay alone makes shrink, a time to generalize in proportion to the inverse of the weight decay, and measures that law in three settings: [[The time to generalize grows as the inverse of the weight decay in networks that grok]] (Sections 2 and 3, Appendix C).
- Induces delayed generalization outside algorithmic data by scaling up the initial weights and training on few examples: an MLP on 1,000 images of MNIST, an LSTM on IMDb reviews and a graph convolutional network on the molecules of QM9 (Section 4). On the full IMDb data and on large samples of QM9 the two losses have similar shapes, and the paper says that grokking cannot be created there by this mechanism.
- Nearly removes grokking on modular addition by holding the norm of a transformer at a small constant value: [[Holding the weight norm at a small constant value nearly removes grokking in a one-layer transformer]] (Section 5.1).
- Argues that grokking is more dramatic on algorithmic data because test accuracy there depends on the learned representation, and that the critical norm is lower for a good representation than for a bad one (Section 5).

## Limits

The explanation is an argument from loss landscapes reduced to one or two variables, not a theorem. The paper says that the U shape should be considered empirically common and not provably universal, and that its account does not necessarily negate the slingshot and random walk accounts (Section 6). Away from algorithmic data the delay appears only with enlarged initial weights and small training sets, and the authors call it relatively weak. In the teacher-student setting, accuracy is the share of examples whose error is below a chosen threshold. The MNIST runs of the main text use the squared error; with the cross-entropy loss the paper describes the results as qualitatively similar but milder, and says that the initial weights have to be enlarged more to induce grokking, for example by a factor of 100 (Appendix E).
