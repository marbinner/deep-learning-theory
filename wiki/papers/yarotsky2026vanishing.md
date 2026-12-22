---
type: paper
title: "Vanishing Initialization Turns Diagonal Tensor Gradient Flow into Greedy Matching"
authors: [Dmitry Yarotsky, Eugene Golikov, Yaroslav Gusev]
year: 2026
venue: "arXiv preprint"
arxiv: "2611.29484"
summary: Describes the whole gradient flow of a tensor model of order three or more from a vanishing initialization, whose order of learning is drawn by the initialization, and applies it to modular addition.
review: draft
---

## What it shows

- Take a sum of rank-one tensors of order three or more, trained by gradient flow from vanishing Gaussian factors to fit a target that is diagonal in orthonormal bases. Its trajectory converges to a staircase. Each step is one rank-one term of the model that learns one component of the target. Which term learns which component, and when, follows from a clock for each pair that the random initialization sets: [[Gradient flow on a diagonal tensor learns one component at a time in an order that the initialization draws]] (Theorem 1).
- When all components of the target have the same size, the staircase becomes a smooth explicit curve in the limit of many terms and components (Theorem 2). After a change of the time variable the curve depends on the ratio of terms to components only.
- Modular addition with complex weights, learned from the whole table, is such a target after a Fourier transform. This gives its loss as a function of the training time: [[On the full modular addition table the loss of a complex tensor model falls along an explicit curve]] (Corollary 1 and Theorem 3).
- With real weights two conjugate frequencies form a block that is not of rank one. With one, two and three real rank-one terms the squared error of such a block can be brought down from 4 to 3, to any value above 1, and to 0 (Proposition 2). From this and from one run with modulus 5 and 7 terms the authors conjecture that gradient flow learns each block in several stages, and that the stages of different blocks interleave (Section 6).

## Limits

- The target is diagonal, with one orthonormal basis for each mode. Real-valued modular addition is not covered by the theorems.
- The model is fitted to every entry of the tensor. There are no held-out examples, and the authors say that the results concern the dynamics of the training loss and neither generalization nor grokking (Section 4).
- Gradient flow and the squared loss.
- The scale of the initialization goes to zero first, with the sizes fixed. How small it has to be as the sizes grow is not known (Section 7).
- The case of order two, a matrix, is outside the theorems.
