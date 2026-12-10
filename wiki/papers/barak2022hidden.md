---
type: paper
title: "Hidden Progress in Deep Learning: SGD Learns Parities Near the Computational Limit"
authors: [Boaz Barak, Benjamin L. Edelman, Surbhi Goel, Sham Kakade, Eran Malach, Cyril Zhang]
year: 2022
venue: "NeurIPS 2022"
arxiv: "2207.08799"
summary: Shows that networks learn sparse parities in time near the statistical-query limit, and proves that the initial population gradient carries the relevant coordinates and that an idealized network has a long plateau.
review: draft
---

## What it shows

Let the label be the parity of a set of $k_1$ of $n_1$ bits, with inputs uniform on $\{\pm 1\}^{n_1}$ and the set drawn at random. The paper writes the number of bits as `n`, the parity degree as `k` and the relevant set as `S`.

- Reports empirically that two-layer MLPs, transformers, single neurons with sinusoidal or zigzag activations and PolyNets solve small instances, with $n_1 \le 30$ and $k_1 \le 4$, in at most $c\,n_1^{\alpha k_1}$ steps for small constants $c$ and $\alpha$, over a range of batch sizes, initializations and losses (Section 3.1, Empirical Finding 1).
- Reports that the training curves have long plateaus followed by sharp drops, and measures hidden progress in the movement of the weights at the relevant coordinates while the loss is flat (Section 3.2, Section 5 and Appendix C.3).
- States that the problem needs $\Omega(n_1^{k_1})$ constant-noise statistical queries, far more than the $\Theta(k_1 \log n_1)$ samples that suffice statistically (Section 2).
- Defines a Fourier gap of the population gradient at the relevant set and shows that the batch gradient at initialization recovers the relevant coordinates from $\widetilde{O}(n_1^{k_1-1})$ samples for the all-ones initialization, and for a random sign-vector initialization the paper states a Fourier gap of at least $n_1^{-\Omega(k_1)}$ (Section 4.1, Definition 1, Proposition 9 and Appendix C.1).
- Proves that, for even $k_1$ and odd $n_1$, there is a symmetric sign-vector initialization and a step-size and weight-decay schedule such that SGD on a two-layer ReLU network of width exponential in $k_1$, with batch size of order $n_1^{k_1}$ on the sparse parity distribution and the hinge loss, reaches expected error $\varepsilon$ (Theorem 4), and that an embedding of dimension $D$ with a linear readout of norm at most $B_1$ cannot fit all sparse parities when $D B_1^2 < \varepsilon^2 \binom{n_1}{k_1}$ (Theorem 5).
- Proves for an idealized architecture, the disjoint-PolyNet, that gradient flow spends almost all of its time above chance error (Theorem 6) and that SGD reaches error $\varepsilon$ within $\widetilde{O}((n_1/k_1)^{2k_1-1} \log(1/\varepsilon))$ steps (Theorem 7).

> [!notation]
> - $n_1$ — the number of input bits. Here $n_1$ counts bits, not samples.
> - $k_1$ — the number of bits whose parity is the label. Here $k_1$ is a count of bits, not an index.
> - $D$ — the dimension of the embedding that the linear method reads. Here $D$ is an embedding dimension, not a depth.
> - $B_1$ — the bound on the norm of the linear readout. Here $B_1$ is a norm bound, not a batch size.
> - $c$ — a universal constant in the bound on the number of steps.
> - $\alpha$ — the exponent in the bound on the number of steps, so that the number of steps is at most $c\,n_1^{\alpha k_1}$.
> - $\varepsilon$ — the accuracy that the error must reach.

## Limits

- The empirical findings are on small instances, $n_1 \le 30$ and $k_1 \le 4$; the paper reports that the power-law exponent worsens for larger numbers of bits (Section 3 and Figure 2).
- The proved convergence result requires a batch size that grows as a power of the number of bits, and the idealized architecture requires the relevant set to have exactly one index in each of $k_1$ disjoint blocks (Section 4.1 and Section 4.2).
- The lower bound is for statistical-query algorithms; the paper notes that noiseless parities are learnable in polynomial time by Gaussian elimination, outside that model (Section 2).
- The paper does not prove that SGD on a fully connected network learns sparse parities with small batches on the uniform distribution; it states this as an open problem (Section 6).