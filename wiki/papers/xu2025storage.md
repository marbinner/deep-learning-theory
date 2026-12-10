---
type: paper
title: "Storage capacity of perceptron with variable selection"
authors: ["Yingying Xu", "Masayuki Ohzeki", "Yoshiyuki Kabashima"]
year: 2025
venue: "arXiv preprint (cs.IT); RIKEN-iTHEMS Report 25"
arxiv: "2512.01861"
summary: "A replica calculation for the storage capacity of a perceptron that selects the best subset of variables to classify random patterns, recovering the Cover-Gardner capacity $2\\rho$ and predicting a higher capacity under optimal selection."
review: draft
---

## What it shows

- The storage problem it solves: $P = \alpha N$ patterns drawn independently and uniformly from $\{+1,-1\}^N$ or the $N$-dimensional sphere, with independent uniform labels in $\{-1,+1\}$, to be classified by a perceptron whose weight vector has exactly $N\rho$ nonzero coordinates (Section 2). For each choice of those $N\rho$ coordinates, the volume of weight vectors that classify every pattern correctly and satisfy the norm constraint $\sum_i c_i w_i^2 = N\rho$ is measured (Section 3, Eq. (3)). The capacity under optimal variable selection, $\alpha_{\mathrm{VS}}$, is computed by a non-rigorous replica calculation of the number of variable-selection clusters that retain a feasible region, with the limit in the number of replicas taken before the limit in the power of the volume (Sections 3–5).
- The Cover–Gardner capacity $\alpha_{\mathrm{CG}} = 2\rho$ appears twice in the calculation. The replica-symmetric entropy density of clusters equals the binary entropy of the selection ratio for every $\alpha < \alpha_{\mathrm{CG}} = 2\rho$, which the paper reads as: for any choice of $N\rho$ variables there is a perceptron consistent with the patterns (Section 5.1); and the overlap $q_1$ converges to $\rho$ as $\alpha$ approaches $\alpha_{\mathrm{CG}} = 2\rho$ from below, so the volume of the feasible region within a typical cluster shrinks and vanishes there (Section 5.2). The paper attributes the general statement to the Cover–Gardner theory: a random subset of $\rho N$ dimensions separates $\alpha N$ random patterns if and only if $\alpha < 2\rho$ (Section 2, Figure 1).
- Above $\alpha_{\mathrm{CG}}$ the feasible region survives in an exponential number of atypical clusters, and the replica-symmetric calculation gives a capacity $\alpha_{\mathrm{VS}} > \alpha_{\mathrm{CG}}$ under optimal selection; the de Almeida–Thouless stability condition is violated above $\alpha_{\mathrm{CG}}$, so the paper presents $\alpha_{\mathrm{VS}}$ as an approximate solution under the replica-symmetric assumption, expected to capture the qualitative behaviour (Sections 5.2, 6).
- A greedy-BIHT algorithm separates random patterns beyond $\alpha_{\mathrm{CG}} = 2\rho$ in numerical experiments at $N = 64, 128, 256$; the experiments did not reach loads beyond $\alpha \gtrsim 1.5$, and the paper reports a discrepancy between the experimental results and the replica-symmetric prediction (Section 6).
- The result is stated as the storage capacity of associative memory models with sparse, asymmetric couplings: more patterns can be stored per coupling than was known before for such networks (Section 7).

## Limits

- The replica calculation is not rigorous; the paper says so itself and calls the method non-rigorous (Section 4).
- The replica-symmetric solution violates the de Almeida–Thouless stability condition above $\alpha_{\mathrm{CG}}$, and the paper's own numerical experiments, which stopped at $\alpha \gtrsim 1.5$, show a discrepancy between the experimental results and the capacity predicted by the replica-symmetric solution (Sections 5.2, 6).
- The patterns are drawn from $\{+1,-1\}^N$ or the sphere, not from a Gaussian, and the weight vector is constrained to have exactly $N\rho$ nonzero coordinates; the dense, unconstrained case is not what the paper computes.

> [!notation]
> - $N$ — the input dimension of the source; the wiki writes it $d$.
> - $P$ — the number of patterns of the source; the wiki writes it $n$.
> - $\alpha$ — the load of the source, $\alpha = P/N$; the wiki writes the load as the number of patterns per input dimension.
> - $\rho$ — the variable selection ratio: the fraction of the coordinates of the weight vector that may be nonzero.
> - $q_1$ — the typical similarity between weight vectors within one cluster of selected variables.
> - $\alpha_{\mathrm{CG}}$ — the Cover–Gardner capacity $2\rho$; $\alpha_{\mathrm{VS}}$ — the capacity under optimal variable selection.
> - $c_i$ — the binary selection variable of coordinate $i$: $c_i = 1$ when the coordinate may be nonzero and $c_i = 0$ when it is zero; the source writes it as the vector `\bm{c}`.