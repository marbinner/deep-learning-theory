---
type: paper
title: "On the Expressive Power of Mixture-of-Experts for Structured Complex Tasks"
authors: [Mingze Wang, Weinan E]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025), Spotlight"
arxiv: "2505.24205"
summary: "Proves that shallow mixture-of-experts networks approximate functions on low-dimensional manifolds at a rate in the intrinsic dimension, and that depth-2L networks with E experts per layer approximate piecewise targets with E^L pieces."
review: draft
---

## What it shows

- Theorem 4.8: for a target on a compact $d$-dimensional smooth manifold in $\mathbb{R}^D$ with a regular atlas, a depth-2 mixture-of-experts network with $E$ experts per layer, each expert a 3-layer $m$-width dense ReLU network, with $m \ge \Omega(E^2)$, approximates the target uniformly with error at most $\tilde O(m^{-\kappa(f^\star|_{U_i})/d \wedge 1/2})$ — the rate is governed by the intrinsic dimension $d$ and the local smoothness, not by the ambient dimension $D$ (Section 4.2, Theorem 4.8, Table 1).
- Corollary 4.9: for a highly regular atlas, whose charts are linear, the same approximation is achieved by a depth-2 network with 2-layer experts of width $m \ge \Omega(E^2)$ and without the chart term in the bound (Section 4.2, Corollary 4.9).
- Theorem 3.1 (the dense baseline the paper quotes): a two-layer $m$-width ReLU network approximates a target with $r$ continuous derivatives on a compact set of the ambient space with error $O(m^{-r/D})$ when $r < (D+3)/2$ and $\tilde O(m^{-1/2})$ otherwise, so its rate carries the ambient dimension $D$ (Section 3.2, Theorem 3.1).
- Theorem 5.2: a target that is a composition of $L$ low-dimensional subfunctions over $E$ chart regions each — $E^L$ pieces in total, with compositional sparsity — is approximated by a depth-$2L$ mixture-of-experts network with $E$ experts per layer and expert width $m \ge \Omega(E^2)$, at rate $\max_{l,i} \tilde O(m^{-\kappa(f^\star_{l,i})/d_l \wedge 1/2})$ (Section 5.2, Theorem 5.2).
- Theorem 5.3 (warm-up): for piecewise targets on $E^L$ unit cubes with one-dimensional subfunctions, a depth-$2L$ network with 2-layer experts of width $m \ge \Omega(E)$ achieves rate $\max_{l,i} O(m^{-\kappa(f^\star_{l,i}) \wedge 1/2})$ (Section 5.2, Theorem 5.3).
- The analysis identifies the roles of the components: the experts approximate the localized subfunctions and the chart maps, while the gating and the first MoE layer perform the exact input-to-expert assignment through the partition of unity (Sections 4.2 and 5.2, "Key insight").
- Experiments: on a circle in $\mathbb{R}^D$, a 1-layer 4-expert MoE with width-10 ReLU experts keeps a test error of about $3.4 \times 10^{-4}$ as $D$ grows from 16 to 128 (Table 3); a depth-2 3-expert MoE approximates a piecewise function with $3^2 = 9$ pieces, against a depth-1 6-expert MoE of comparable size (Section 6, Table 3 and Experiment II).

## Limits

- The theorems are existence results about the best choice of weights: they construct the approximating network and say nothing about whether training finds it (the paper does not address optimization).
- The theorems bound the uniform approximation error on the manifold itself; they do not bound the error off the support of the data.
- The dense comparison of Table 1 compares rates per width, not the number of activated parameters: the paper argues the activated-parameter comparison in words (Section 4.2), and does not state it as a theorem.
- The experiments are small (width 10 experts, up to $D = 128$) and the paper itself frames them as validation of the insights, not as tests at scale (Section 6).

> [!notation]
> - $E$ — the number of experts per layer of a mixture-of-experts network, and the number of charts of each factor's atlas, as the source defines them.
> - $\mathcal{M}$ — the compact smooth manifold the target is defined on, and the product of its factor manifolds in the depth-$2L$ setting.
> - $D$ — the ambient dimension: the dimension of the space $\mathbb{R}^D$ in which the manifold is embedded.
> - $U_i$ — the $i$-th chart of the atlas of the manifold.
> - $\kappa(f^\star)$ — the smoothness exponent of the target $f^\star$ or of a chart map, as the source's Eq. (3) defines it: the largest order of derivative that is continuous, as in [[Smoothness exponent]].
> - $r$ — the order of the continuous derivatives of the target in the dense baseline of Theorem 3.1: the source writes it `K`, which this wiki renames because $K$ is a kernel.