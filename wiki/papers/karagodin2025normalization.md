---
type: paper
title: "Normalization in Attention Dynamics"
authors:
  - Nikita Karagodin
  - Shu Ge
  - Yury Polyanskiy
  - Philippe Rigollet
year: 2025
venue: "39th Conference on Neural Information Processing Systems (NeurIPS 2025)"
arxiv: "2510.22026"
summary: "Models several transformer normalization schemes as different speed-regulation factors on the same normalized attention flow, proving asymptotic clustering and contrasting exponential and polynomial clustering rates."
review: draft
---

## What it shows

- Writes the directional part of token evolution under Post-LN, Pre-LN, Mix-LN, Peri-LN, nGPT and sqrt-scaling as one normalized attention flow on the sphere with a scheme-dependent speed-regulation factor $s_j(t)$, and records the accompanying radial equations (Section 2.3, Eq. (NA) and Table 2).
- Proves that the directions cluster asymptotically to one point for Post-LN, nGPT and sqrt-scaling from uniform initial directions, and for Pre-LN, Mix-LN and Peri-LN either the directions synchronize or the smallest radial growth rate vanishes, from a standard Gaussian initialization; for Pre-LN and Peri-LN with $N \le \mathrm{e}^{\beta}$ synchronization is unconditional (Theorem 3.1 and Corollary 3.2).
- Under symmetric orthogonal initialization with $Q = C = V = I_d$, computes the initial and terminal rates of the common cosine similarity for every scheme: terminal rates are $c\mathrm{e}^{-2t}$ for Post-LN, $c/t^3$ for Pre-LN, Mix-LN and Peri-LN, $c\mathrm{e}^{-4\sqrt{t}}/\sqrt{t}$ for sqrt-scaling, and $c\alpha_t$ times an exponential of minus twice the integral of the trainable scale over time for nGPT (Theorem 4.1).
- Inside a local cone, proves linear radial growth for Pre-LN and Peri-LN and gives the order of decay of a variance proxy of the token directions: proportional to the proxy itself for Post-LN, to the proxy over $t$ for Pre-LN, Peri-LN and Mix-LN, to the proxy over $\alpha_t$ for nGPT, and to the proxy over $\sqrt{t}$ for sqrt-scaling (Theorem 4.3).
- Compares initial angular displacement for uniformly random initial directions and bounded weight matrices (Theorem 4.2) and reports simulations with random weight matrices.

> [!notation]
> - $N$ — the number of tokens; the source writes `n`.
> - $\beta$ — the inverse temperature of the attention.
> - $s_j(t)$ — the speed-regulation factor of token $j$ at time $t$.
> - $Q$ — the query matrix.
> - $C$ — the key matrix; the source writes `K`.
> - $V$ — the value matrix.
> - $c$ — a positive constant that may change from line to line.
> - $\alpha_t$ — the trainable time-dependent scale of nGPT.

## Limits

The analysis is for the normalized-attention ODE with tied or restricted weight matrices, omitting feed-forward layers and the rest of a transformer. The authors state that their convergence argument gives neither an explicit rate nor any metastability guarantees, that they bound only initial and terminal speeds and leave the intermediate regime and general comparison of flows open, and that random weights in Pre-LN produce a different radial growth than the tied-weight prediction (Section 5).
