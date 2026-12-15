---
type: paper
title: "On the Expressive Power of Deep Polynomial Neural Networks"
authors: [Joe Kileel, Matthew Trager, Joan Bruna]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1905.12207"
summary: "Studies deep networks with monomial activation and measures the expressiveness of an architecture by the dimension of its functional variety, bounding this dimension and proving exact formulas for high activation degrees."
review: draft
---

## What it shows

- A fixed architecture and activation degree give a polynomial parametrization from weights to polynomial maps, whose image is a functional space with Zariski closure an irreducible algebraic variety, the functional variety (Section 2); see [[Deep polynomial network (definition)]] and [[Dimension of a deep polynomial network's functional variety]].
- For linear networks, where the activation degree is one, the functional variety is the determinantal variety of matrices of rank at most the smallest width, of dimension equal to the smallest width times the sum of the two outer widths minus the smallest width (Example 2).
- The dimension of the functional variety satisfies the upper bound of Theorem 14, and equals the parameter-count bound minus the hidden scaling symmetries for sufficiently high activation degree conditional on Conjecture 16, or unconditionally with varying activation degrees per layer (Theorem 14).
- The paper relates filling architectures to convex functional spaces (Proposition 5 and Proposition 6), gives a bottleneck bound on filling widths (Theorem 19), and connects deep polynomial networks to tensor decompositions (Section 3).

## Limits

- The exact high-degree equality is conditional on the algebraic Conjecture 16 in its single-degree form.
- The functional variety is the Zariski closure of the image of the parametrization, which can contain more polynomials than the image over the reals (Remark 1); the dimension of the closure agrees with that of the image.
- The analysis concerns expressive power of the function class, not training dynamics or generalization.
