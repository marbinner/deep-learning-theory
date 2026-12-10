---
type: paper
title: "Deep Equilibrium Models."
authors: ["Shaojie Bai", "J. Zico Kolter", "Vladlen Koltun"]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1909.01377"
summary: "Introduces the deep equilibrium model, which outputs the fixed point of one weight-tied layer, trains it by implicit differentiation at constant memory, and evaluates it on language modelling and a copy-memory task."
review: draft
---

## What it shows

- Defines the deep equilibrium model (DEQ) as the fixed point of a single layer, equivalent to an infinite-depth weight-tied network (Section 3).
- Proves that the gradient of a loss at the equilibrium can be computed by implicit differentiation, with one inverse-Jacobian factor and no storage of intermediate activations (Theorem 1 and Appendix A).
- Proves that stacking DEQ modules adds no representational power over one DEQ module (Theorem 2 and Appendix B).
- Proves that any $L$-layer feedforward network can be represented by a weight-tied, input-injected network of the same depth with a hidden layer as wide as the sum of the original hidden layers (Theorem 3 and Appendix C).
- Reports that DEQs instantiated as trellis networks and weight-tied transformers reduce training memory by over 80% (up to 88%) relative to layer-based networks of similar size on Penn Treebank and WikiText-103 (Section 5.2, Tables 2 and 3).

## Limits

The paper does not prove that the fixed-point iteration converges for the layers it trains: it says the layer "needs to be stable and constrained" and that its instantiations are examples of stable transformations (Section 3.2). The language-model experiments use Broyden's method with fixed tolerances, and the reported speed and memory are measured on those implementations, not derived. The paper does not establish a general advantage of DEQs over explicit networks in accuracy.
