---
type: paper
title: "On the Emergence of Induction Heads for In-Context Learning"
authors: [Tiberiu Musat, Tiago Pimentel, Lorenzo Noci, Alessandro Stolfo, Mrinmaya Sachan, Thomas Hofmann]
year: 2025
venue: "arXiv preprint"
arxiv: "2511.01033"
summary: "Proves for a simplified two-layer transformer that training on an in-context lookup task stays in a 19-dimensional subspace, and that three of these parameters form an induction head in a time quadratic in the number of pairs."
review: draft
---

## What it shows

- Trains a two-layer transformer with merged key-query matrices, no value matrices and a residual stream that concatenates, on a list of item-label pairs followed by a query item (Section 3.1).
- Proves that gradient descent on the population loss from zero weights keeps the three weight matrices in a subspace of 19 dimensions, whatever the size of the model, when the data distribution is invariant to rotations (Theorem 1).
- Observes that three of the 19 parameters grow and that together they are an induction head; training these three alone gives similar curves (Section 3.3).
- Proves for the three-parameter model, with orthonormal inputs and the query always in the last pair, that the parameters reach one half in a fixed order and that the last one does so at a time of the order of the square of the number of pairs (Theorem 2, Corollary 1). Simulations of this model agree (Figure 6).
- Finds the same three structures, in the same order, in a standard two-layer attention-only transformer trained with AdamW and the cross-entropy loss (Section 4).

## Limits

- The quadratic time is proved for the three-parameter gradient flow and not for the 19-parameter dynamics. The proof also forbids a position to attend to itself (Appendix B.2).
- The task is exact matching of items; the model has no layer normalization and no feed-forward layers; and the authors say that orthonormal inputs and zero initialization may matter for the emergence time (Section 8).
- How the quadratic law translates to data closer to natural language is left as an open question by the authors.
