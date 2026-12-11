---
type: paper
title: "The Illusion of State in State-Space Models"
authors: [William Merrill, Jackson Petty, Ashish Sabharwal]
year: 2024
venue: "International Conference on Machine Learning (ICML) 2024"
arxiv: "2404.08819"
summary: Proves that non-gated and diagonal state space models, including S4 and Mamba, lie in uniform TC0 and so cannot solve NC1-hard state-tracking problems such as permutation composition; an input-dependent transition matrix escapes the bound.
review: draft
---

## What it shows

- A log-precision generalized linear state space model whose transition, input, output and skip matrices do not depend on the input is computed by a log-space-uniform constant-depth threshold circuit family (Theorem 4.2), and so is S4 (Corollary 4.3).
- The same holds for a log-precision model whose transition matrix is diagonal and whose matrices are computable by such circuits from the input (Theorem 4.4), and so for the S6 layer used by Mamba (Corollary 4.5). It also holds when the transitions are simultaneously diagonalizable (Theorem 4.6).
- Assuming that the two circuit classes differ, no log-precision state space model with the S4 or S6 architecture solves the word problem for the symmetric group on five elements, or any other problem complete for log-space-uniform `NC^1` (Corollary 4.7). The paper reads this as a failure of state tracking: permutation composition underlies tracking chess moves in source–target notation, evaluating code and tracking entities in a narrative.
- Making the transition matrix depend on the input, as in Liquid S4, gives a one-layer log-precision model that recognizes every regular language, including the permutation word problem, up to a beginning-of-string symbol (Theorem 5.2); adding a nonlinearity to the recurrence does the same (Theorem 5.1).
- In experiments, S4, Mamba and transformers need a depth that grows with the sequence length to reach ninety percent test accuracy on the word problem of the alternating group on five elements, while a one-layer RNN and the input-dependent model solve arbitrarily long sequences (Section 6, Figure 3).

## Limits

- The containment is for the convolutional form of the layer, under the assumption that it computes the same function as the recurrent form; over floating point the two are not guaranteed to agree (Section 2.1, footnote 3).
- The separation from RNNs is asymptotic and conditional on the two circuit classes differing, which is not proved.
- The paper analyzes a bounded number of layers. The earlier claim that linear SSMs simulate general recurrent models assumed unbounded depth (Section 1).
- The experiments use small models trained on synthetic group word problems; the paper does not claim that they settle what large pretrained models learn.
