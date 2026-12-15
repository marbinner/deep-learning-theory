---
type: paper
title: "Addressing common misinterpretations of KART and UAT in neural network literature"
authors: ["Vugar E. Ismailov"]
year: 2026
venue: "Neural Networks, volume 196, article 108361 (2026)"
arxiv: "2408.16389"
doi: "10.1016/j.neunet.2025.108361"
summary: "States the Kolmogorov-Arnold representation theorem precisely, and corrects the common claims that it covers discontinuous functions or functions on arbitrary bounded domains."
review: draft
---

## What it shows

- **The theorem, and what it does not cover.** Remark 1 states the Kolmogorov-Arnold representation theorem for continuous functions on the unit cube, with the inner functions universal and the outer functions depending on the target, and says that the theorem covers continuous functions on the cube or on compact sets, and that the versions for discontinuous functions or for bounded domains do not follow from it.
- **The extension to every function.** Theorem 1 states that the same representation, with a single outer function instead of $2d+1$ of them, holds for every function on the unit cube, continuous or not, the outer function being as regular as the target; Corollary 1 carries it to any bounded domain, which the paper says does not follow from the original theorem (the paragraph before Corollary 1).
- **The inner functions are not smooth.** Remark 4 says that the inner functions of a representation of this kind can be at most Lipschitz, unlike the smooth activations available to a multilayer perceptron.
- **The width needed for universality.** Theorems 2 to 6 and the conjecture at the end give fixed-width universal approximation results for one-hidden-layer and two-hidden-layer networks, and conjecture that for a deep network with $d$ inputs ($d>1$) and a single output the minimum number of hidden neurons for universality is $3d+1$.

## Limits

- The paper is a note on the interpretation of the two theorems, not a survey of approximation theory; it states its Theorem 1 with a reference to its earlier work and does not prove it, and it quotes the classical theorem of Kolmogorov without proof.
- Its new statements on width are about existence of approximating networks with chosen weights, not about training, and the conjecture on the minimal number of neurons is not proved (Remark 4).
- The attribution of the classical theorem to Kolmogorov (1957) is by reference; the paper does not reproduce his argument.
