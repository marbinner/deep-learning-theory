---
type: paper
title: "Dynamic metastability in the self-attention model"
authors:
  - Borjan Geshkovski
  - Hugo Koubbi
  - Yury Polyanskiy
  - Philippe Rigollet
year: 2024
venue: arXiv preprint
arxiv: "2410.06833"
summary: "Proves that tokens of the self-attention flow started in well-separated groups remain near those groups for a time growing exponentially in the inverse temperature, before collapsing to one cluster."
review: draft
---

## What it shows

- For a configuration of tokens confined to spherical caps around $k$ well-separated points, with the inverse temperature and cap radius satisfying the separation condition of Definition 1.1, the self-attention flow keeps every token inside its expanded cap up to $T_2 \ge \varepsilon N^{-1}\exp((1-\alpha)\beta)$ and, for $0 < \mu < 1 - \alpha - O_{\beta,N}(1/\beta)$ with $\mu(\beta)=\Omega(1)$, after a time $T_1 \le 2N\exp(8\varepsilon\beta) + \mathrm{e}N\mu\beta^2/(\beta-1)$ makes the tokens within each cap satisfy $\lVert x_i(t) - x_j(t) \rVert^2 \le 2\exp(-\mu\beta)$ for all $t \in [T_1,T_2]$ (Theorem 1.2, for both the normalized and unnormalized self-attention flows).
- The paper also reinterprets the long metastable period through the interaction energy; the Otto–Reznikoff slow-motion framework bounds the escape time on the circle (Corollary 3.6), while the general Theorem 1.2 is proved by ODE arguments independent of that framework (Sections 1.2.1, 2 and 3).
- On the circle, for a modified unnormalized flow in which collisions are enforced (Definition 6.3) and for well-prepared initial configurations (Definition 6.1), a time rescaling makes the energy converge to a piecewise constant staircase profile as $\beta \to \infty$ (Theorem 6.4); the paper does not prove a general picture in higher dimensions (Section 6).
- Shows that projected Gaussian mixtures are $(\beta,\varepsilon)$-separated with high probability, and gives a high-dimensional freezing consequence for uniformly drawn points when the dimension is much larger than the number of tokens (Section 4).

> [!notation]
> - $N$ — the number of tokens; the source writes `n`.
> - $\beta$ — the inverse temperature of the attention.
> - $\mu$ — the exponent in the intra-cluster distance bound; the source writes `\lambda`.
> - $\varepsilon$ — the cap-radius parameter.
> - $\alpha$ — the largest inner product between points of two distinct expanded caps.
> - $T_1$ — the time after which tokens inside each cap are exponentially close.
> - $T_2$ — the time up to which every token stays inside its expanded cap.

## Limits

The theorem is for the self-attention flow with parameter matrices equal to the identity (or its unnormalized variant) and initial tokens already in separated caps; it does not analyze a full transformer, learned parameter matrices, multiple heads or feed-forward layers. The lower bound on the escape time is exponential in the inverse temperature but is not a sharp asymptotic for the merging time, and the paper says that the dynamics beyond the metastable window are not characterized in general (Section 6, Problem 2 and Problem 3).
