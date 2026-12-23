---
type: paper
title: "Universality of Gradient Descent Neural Network Training"
authors: [Gerrit Welper]
year: 2020
venue: "Neural Networks 150, 259–273 (2022)"
doi: 10.1016/j.neunet.2022.02.016
arxiv: "2007.13664"
summary: "Extends a given network by a specially built part such that gradient descent on the squared loss carries out any given algorithm that computes weights, one step of a Turing machine in each step of training."
review: draft
---

## What it shows

- **Question.** Let some algorithm find good weights for a network and a data set. Can the network be changed so that plain training by gradient descent finds these weights?
- **Answer (Proposition 2.1).** Let a Turing machine compute the weights from the training set, with numbers of finite precision. Then there are a larger network that contains the given one, a start and learning rates, for which training on the original data with the squared loss ends with the same predictions as the network with the computed weights. The training takes one step more than the machine. The labels must not all be zero, and the training stops when the loss falls below a number that belongs to the construction.
- **How.** Weights of the added part hold the state, the tape and the position of the machine. A step of training changes them as a step of the machine does. The added part contains products, square roots, ReLU units, operations that stop the gradient, and a conversion of numbers into bits. One group of weights is kept in a simplex and trained by the method of Frank and Wolfe.
- **Size (Corollaries 2.2 and 2.3).** If the loss must never rise, the added layers have a width that is exponential in the length of the tape. If it may rise, a width in proportion to the length of the tape is enough.

## Limits

- The added network is built for the given machine. The author calls it carefully handcrafted and not meant for practice. The data has no part in the construction, and nothing is said about usual networks.
- The rule of training is gradient descent only for some of the weights.
- What is said here was read in version 1 on arXiv, of July 2020: Sections 1 to 3. The version in the journal, where the title is written "Universality of gradient descent neural network training", was not opened. Of the proofs in Sections 4 and 5 only the statements were read.
