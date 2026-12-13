---
type: paper
title: "Softmax Transformers Adaptively Learn Heterogeneous Functions in In-Context Nonparametric Regression"
authors: ["Thomas Anato", "Mana Sakai", "Masaaki Imaizumi"]
year: 2026
venue: arXiv preprint
arxiv: "2612.17155"
summary: "A softmax transformer trained on tasks from Besov classes achieves the minimax rate, up to logarithmic factors, for in-context nonparametric regression, including the heterogeneous regime with integrability index p below 2."
review: draft
---

## What it shows

- Each task's regression function lies in a Besov ball $\mathcal{B}_{p,q}^{s}([0,1])$ with $1 \le p, q \le \infty$ and smoothness $s > (1/p - 1/2)_{+}$, observed at $N$ points with Gaussian noise, and the transformer is an empirical risk minimizer over a fixed transformer class trained on $T$ tasks.

> [!notation]
> - $\mathsf{p}$ — the integrability index of the Besov ball that the target lies in. Here $\mathsf{p}$ is the integrability index of the target class, not the number of trainable parameters.
> - $q$ — the summability index of the Besov ball that the target lies in.
> - $s$ — the smoothness index of the Besov ball that the target lies in.
> - $N$ — the number of in-context observations of one task: the context length.
> - $T$ — the number of training tasks the transformer is pretrained on.
> - $C$ — a positive constant that may change from line to line, as in the source.
> - $\Pi$ — the task distribution: the distribution each task's regression function is drawn from.
> - $P$ — the parameter count of the transformer class: the number of entries of the weight matrices of the construction.
> - $\varepsilon$ — the resolution of the covering: the radius of the balls that cover the transformer class in the covering-number bound of Proposition 4.2.

- The risk of the in-context transformer empirical risk minimizer is at most $C[(\log N / N)^{2s/(2s+1)} + N^{3/2}(\log N)^{3}\log T / T]$ (Theorem 3.1); with $T \ge N^{5/2}(\log N)^{5}$ the first term alone remains (Corollary 3.2), the minimax rate for Besov classes up to a logarithmic factor. Both guarantees hold for $s > (1/\mathsf{p} - 1/2)_{+}$ and the task distribution supported on the ball.
- The rate is minimax optimal up to logarithmic factors: no learning and prediction rule, whatever its pretraining, achieves better risk uniformly over task distributions on the Besov ball (Proposition 3.3). The hard task distribution depends on $N$, so this is a worst-case benchmark over task distributions, not a lower bound for every fixed $\Pi$ (the source says so at the end of the proof of Proposition G.2).
- Under uniform design, clipped affine-in-response rules — the class that contains the constructions of previous in-context regression analyses — are rate-suboptimal throughout the heterogeneous regime $\mathsf{p} \in [1,2)$ with $s > 1/\mathsf{p} - 1/2$ (Proposition 3.5).
- The construction is a ten-block, $O(\log N)$-head softmax transformer that approximates a spatially adaptive Lepski-type kernel estimator, with mean squared approximation error of order $N^{-1}$ (Theorem D.15); the covering number of the transformer class at resolution $\varepsilon$ obeys the bound of Proposition 4.2, in which the parameter count multiplies a logarithmic factor.
- A smaller three-block transformer trained from random initialization by gradient-based optimization beats Nadaraya–Watson smoothers and RBF kernel ridge regression on heterogeneous tasks at every tested context length, with decay exponents below the nominal minimax one for every method tested, and the paper says the results do not verify the theoretical rate (Section 5).

## Limits

- The guarantees concern empirical risk minimizers over a transformer class whose sizes are prescribed by the proof; they do not characterize gradient-based pretraining, and the multivariate case and real-world data are left to future work (Section 6). The lower bound does not establish optimality of the sufficient pretraining budget: the hard task distribution depends on $N$ (the source says so at the end of the proof of Proposition G.2).
- The heterogeneous regime covered is $p \in [1,2)$ with $s > (1/p - 1/2)_{+}$; Kim et al. (2024) cover $p \ge 2$ under $s > 1/p$, which the source's Table 1 records.
- The simulation says the finite-sample exponents are below the nominal minimax exponent over the tested range, and "do not verify the theoretical rate" (Section 5).
