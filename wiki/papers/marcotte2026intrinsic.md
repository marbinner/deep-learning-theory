---
type: paper
title: "Intrinsic training dynamics of deep neural networks"
authors: [Sibylle Marcotte, Gabriel Peyré, Rémi Gribonval]
year: 2026
venue: "International Conference on Learning Representations (ICLR 2026)"
arxiv: "2508.07370"
summary: Asks when gradient flow on the parameters gives an autonomous equation for a function of them, and answers it for the path lifting of ReLU networks and for the product matrix of linear networks.
review: draft
---

## What it shows

- If the loss factors through a function of the parameters, gradient flow moves the value of that function by a matrix applied to the gradient of the outer loss. The paper names three properties under which that matrix is a function of the value and of the initialization alone: intrinsic recoverability, the intrinsic metric property and the intrinsic dynamic property, each of which implies the next (Definitions 2.6, 2.10 and 2.15, Lemmas 2.11 and 2.16).
- The metric property needs an inclusion of kernels, which gives a test for failure (Theorem 2.14), and recoverability holds exactly if the differentials of the function and of the conservation laws have no common kernel (Theorem 2.17).
- For ReLU networks of any depth, with skip connections and with ReLU, linear and max-pooling units mixed, recoverability holds near every parameter vector with no zero entry, when the function is the path lifting (Corollary 3.3).
- For a multilayer ReLU network with at least two units in every layer, the input and the output layer included, the known conservation laws, one for each hidden unit, are all there are on the set of parameters with at most one zero entry (Corollary 3.4).
- For a two-layer linear network, the product matrix obeys an equation of its own if both factors have full rank, the width is at most the input and the output dimension, and the difference of the two hidden Gram matrices is a multiple of the identity (Theorem 3.8). If that difference is not such a multiple, a stronger form of the property fails for every width up to the larger of the two dimensions (Theorem 3.9).
- When the product is a single number, it obeys an equation of its own from every initialization (Proposition 3.10).
- For linear networks of any depth with square weight matrices, the relaxed balanced condition gives the property too (Theorem 3.11), and for linear neural ordinary differential equations the metric has a closed form (Theorem 3.13).

## Limits

Everything is about gradient flow in continuous time, with a loss that depends on the parameters through the chosen function only. The ReLU result is local, and the path lifting has more entries than the network has parameters, although its values lie on a set of lower dimension. The paper gives no error bound for an initialization that is only close to the relaxed balanced condition, and it leaves the two-layer case with a width above both dimensions open. The authors state that they used large language models to polish the writing and as a tool for some of the proofs (Appendix N).
