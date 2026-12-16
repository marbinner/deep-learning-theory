---
type: paper
title: "What Causes Polysemanticity? An Alternative Origin Story of Mixed Selectivity from Incidental Causes"
authors: [Victor Lecomte, Kushal Thaman, Rylan Schaeffer, Naomi Bashkansky, Trevor Chow, Sanmi Koyejo]
year: 2023
venue: arXiv preprint
arxiv: "2312.03096"
summary: Shows that polysemantic neurons can arise in autoencoders from regularization and hidden-layer noise even when there are enough neurons to represent every feature.
review: draft
---

## What it shows

- Studies a shallow nonlinear autoencoder with tied weights, at least as many hidden units as features ($m\ge N$), no biases and the standard basis vectors as data, so that a monosemantic solution exists.
- Shows that an $\ell_1$ penalty on the hidden activations induces a winner-take-all dynamic: by chance the largest coordinates of some encodings share a neuron (not necessarily the largest weights at initialization), and training strengthens the overlap.
- Predicts and measures about $N^2/(4m)$ polysemantic neurons when there are $N$ features and $m$ hidden units, a trend confirmed for $N=256$ and $m$ from 256 to 4096.
- Shows that with the $\ell_1$ penalty removed, hidden-layer noise whose distribution is symmetric around $0$, has variance $\sigma^2$ and fourth central moment $\mu_4$, and has negative excess kurtosis pushes the encodings towards sparsity through an implicit regularization-like term when the encodings are fully learned, have unit norm, no interference and sufficiently negative pairwise dot products; in experiments bipolar noise pushes them towards sparsity while normal noise has no observable effect on sparsity, and polysemanticity appears in one example under bipolar noise.
- Presents this as a second, non-mutually exclusive origin story of polysemanticity, which it calls incidental polysemanticity.

> [!notation]
> - $N$ — the number of features.
> - $\mu_4$ — the fourth central moment of the hidden-layer noise distribution.

## Limits

The experiments are on small shallow autoencoders with tied weights and basis-vector data. The paper does not measure how much of the polysemanticity in large trained networks is incidental rather than caused by a shortage of neurons; it calls for work that distinguishes the two.
