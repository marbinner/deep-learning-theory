---
type: paper
title: "Nearly-tight VC-dimension and pseudodimension bounds for piecewise linear neural networks"
authors: [Peter L. Bartlett, Nick Harvey, Christopher Liaw, Abbas Mehrabian]
year: 2019
venue: "Journal of Machine Learning Research 20 (2019) 1-17"
arxiv: "1703.02930"
summary: "Proves that a piecewise linear network with W parameters and L layers has VC dimension O(W L log W), and constructs ReLU networks with VC dimension Ω(W L log(W/L)), which is tight up to a logarithm."
review: draft
---

## What it shows

- Defines the growth function, shattering and the VC dimension of a class of binary classifiers, and the pseudodimension of a class of real-valued functions; for a fixed neural-network architecture the two coincide (Definition 1, Definition 2 and the paragraph after them).
- Proves the upper bound: for a network with `W` parameters, `U` units and `L` layers whose activations are piecewise polynomials with a constant number of pieces, the VC dimension is of order `W L log U + W L^2 log d`, where the effective depth is at most `L` and `d` is the degree; for piecewise linear activations this is of order `W L log U`, and with `U` at most `W` it is of order `W L log W` (Theorem 6).
- Proves the lower bound: for all `W` and `L` with `W > C L > C^2` there is a ReLU network with at most `L` layers and at most `W` parameters whose VC dimension is at least `W L log(W/L)` divided by a universal constant (Theorem 3).
- Proves the tight bound in terms of the number `U` of non-linear units: of order `W U` for ReLU networks, matching a construction whose VC dimension is of order `W U` (Theorem 8, Theorem 9 and Remark 10).
- Shows that all the bounds hold for the pseudodimension as well, and that the bit-extraction technique behind the lower bound cannot be pushed beyond a logarithm of the parameters per layer (Theorem 5 and Remark 12).

## Limits

- The bounds are worst case over architectures with a given number of parameters and layers, not over the networks that a training algorithm visits; the paper is about the function class, not about generalization of trained networks.
- The upper and lower bounds of Theorem 6 and Theorem 3 differ by a logarithm: they give $\Theta(W L \log W)$ when $L$ is much smaller than $W^{0.99}$, and leave the range $W^{0.99} \ll L \ll W$ open (Section 1.1).
- The lower bound is an existence statement: it exhibits a network architecture for each pair of sizes, not a property of every network of that size.
- The paper treats feed-forward networks whose units see only earlier layers; it does not cover recurrent networks or networks with weight sharing.