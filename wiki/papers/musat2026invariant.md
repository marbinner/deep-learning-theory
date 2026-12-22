---
type: paper
title: "Invariant Learning Dynamics of Transformers in Inductive Reasoning Tasks"
authors: [Tiberiu Musat, Tiago Pimentel, Nicolas Zucchet, Thomas Hofmann]
year: 2026
venue: "arXiv preprint"
arxiv: "2607.11875"
summary: "Proves that an attention-only transformer trained with expected gradients on lists of token blocks never leaves a low-dimensional linear set of weights if it starts there, and studies the competition of circuits on it."
review: draft
---

## What it shows

- Defines a class of tasks, in which the next token follows from a list of token blocks, that contains in-context recall, in-context n-grams and multi-hop induction (Section 2).
- Proves that a linear set of key-query and output weights, built from a few elementary actions on tokens and positions, is preserved by gradient descent with the expected gradient (Theorem 1 and Corollary 1). For two layers with one head each on in-context bigrams it has 28 dimensions.
- Observes that the weights of a two-layer transformer trained by SGD become aligned with the set, and that four of the 28 directions grow: three form an induction head and one stores the associations in the weights (Section 4.2, Appendix D).
- Proves that a saturated in-weights circuit multiplies the gradient of the induction circuit by the share of queries it cannot answer (Theorem 2), and that repeating the relevant block $b$ times multiplies this gradient by $b$ when the context is long (Theorem 3).
- Observes that in a three-layer model the initial strengths of two directions decide which of three possible induction circuits forms, with sharp boundaries (Section 4.3).
- Uses the invariant set to search for circuits in trained networks. In two five-layer networks trained on two-hop recall, a greedy search keeps 7 and 5 of 1428 directions, with accuracies of 0.92 and 0.84 where the full networks have 0.94 and 0.91. In each, four of the directions are the steps expected of an induction head over two hops (Section 5, Appendix F).

## Limits

- The authors prove that the set is invariant and say that they do not prove that it attracts training; that is only observed in their experiments (footnote 3).
- The invariance is for the exact expected gradient, for merged key-query matrices, and for fixed orthogonal value maps. Learnable value maps and separate key and query matrices are treated in a sketch (Appendix A.4).
- Theorems 2 and 3 compare gradients at a fixed point of weight space. They give no time at which a head forms.
- The attention experiment of Section 4.2 is one run with one seed on a small synthetic task (Appendix D.1).
