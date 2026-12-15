---
type: paper
title: "Neural network learns low-dimensional polynomials with SGD near the information-theoretic limit"
authors: [Jason D. Lee, Kazusato Oko, Taiji Suzuki, Denny Wu]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2406.01581"
summary: Proves that layer-wise SGD that reuses each Gaussian minibatch for two steps learns single-index polynomials with near-linear samples and time, and more generally scales with the generative exponent.
review: draft
---

## What it shows

- Studies a two-layer network with $N$ neurons, Hermite-polynomial activations with randomized coefficients and uniform biases, on isotropic Gaussian inputs and a single-index target $f_\star(x) = \sigma_\star(\theta^\top x)$ with polynomial link (Assumptions 1 and 2). Training is a two-phase SGD algorithm that draws a fresh batch every two steps and reuses that batch in the two consecutive gradient updates (Algorithm 1).
- Proves that Phase I of Algorithm 1 achieves weak recovery of the target direction after $\tilde{O}(d)$ steps and samples (Theorem 1), then strong recovery after another steps of order $\tilde{O}(d)$ divided by the square of the accuracy, as written in words below (Theorem 2), and that a ridge regression for the second layer on fresh samples gives population squared error of order the square of the accuracy target (Proposition 5). Combining the phases gives near-linear sample and runtime complexity for polynomial links (Section 3.2).
- Shows the mechanism: the second gradient step on the same example produces a non-correlational term in which the label is transformed by the derivative of the activation; for polynomial links a monomial transformation reduces the information exponent to at most two, and to one when the link is not even (Proposition 6).
- States the general guarantee in terms of the generative exponent $p_\star$: a sample and runtime complexity of order $d^{(p_\star - 1)\vee 1}$ up to logarithmic factors, with a student activation chosen from the link's degree or generative exponent (Section 1.1, Proposition 9 and Proposition 10). For $p_\star = 2$ this gives the phase-retrieval-type logarithmic factor, and for polynomial links it gives $n = \tilde{\Theta}(d)$.
- Says the result disproves the conjecture of [[abbe2023leap]] that $n \asymp d^{p/2}$ is optimal for SGD with the squared or correlation loss (Section 1.1), and compares the separation with one-pass online SGD and with the concurrent work [[arnaboldi2024repetita]] (Section 1 and Section 3).

## Limits

- The algorithm is more specific than plain multi-pass SGD: Phase I uses layer-wise normalized projected updates with an interpolation step and a fresh sample every two steps, and Phase II is ridge regression on the second layer. The source notes that its randomized activation construction uses knowledge of the target degree, and for non-polynomial links knowledge of $p$, $p_\star$ and the transformation degree $I$ (Appendix B.1).
- The formal guarantees are asymptotic in the dimension, single-index only and for polynomial links with fixed degree; the error bounds hide constants depending on the target degree, possibly exponentially.
- The paper leaves as future work the extension to multi-index targets, hierarchical targets and simultaneous training of all layers without the layer-wise schedule (Section 6). It writes label noise in the data model but its stated assumptions and guarantees are on the single-index link.

> [!notation]
> - $N$ — the number of hidden neurons in the source's network; this note uses $N$ only when quoting the source and otherwise writes the wiki's width $m$.
> - $p_\star$ — the generative exponent of the single-index link.
