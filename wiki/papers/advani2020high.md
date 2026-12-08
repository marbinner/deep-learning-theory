---
type: paper
title: "High-dimensional dynamics of generalization error in neural networks"
authors: [Madhu S. Advani, Andrew M. Saxe, Haim Sompolinsky]
year: 2020
venue: Neural Networks 132, 428–446
arxiv: "1710.03667"
doi: 10.1016/j.neunet.2020.08.022
summary: An average-case analysis of gradient descent in high-dimensional linear models, showing that overtraining is worst when parameters and samples are equal in number.
review: draft
---

## What it shows

- Uses random matrix theory and exact solutions in linear models to derive the dynamics of training and generalization error under gradient descent, in the regime where the number of parameters is comparable to or larger than the number of examples.
- Overtraining is worst at intermediate network sizes, when the effective number of free parameters equals the number of samples, and can be reduced by making the network smaller or larger. This is the peak of [[double descent]], before the name.
- In the high-dimensional regime, low generalization error requires starting from small initial weights.
- In non-linear networks, making the network very large does not harm generalization.

## Limits

The exact results are for linear models. The arXiv preprint, by the first two authors, dates from 2017.
