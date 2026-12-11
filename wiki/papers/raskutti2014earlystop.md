---
type: paper
title: "Early stopping and non-parametric regression: An optimal data-dependent stopping rule"
authors: [Garvesh Raskutti, Martin J. Wainwright, Bin Yu]
year: 2014
venue: "Journal of Machine Learning Research 15(11):335-366"
arxiv: "1306.3574"
doi:
summary: "A stopping rule computed from the data, without hold-out or cross-validation, for early-stopped gradient descent in a reproducing kernel Hilbert space, which attains the minimax rate for kernels with polynomial eigendecay."
review: draft
---

## What it shows

The paper studies early stopping of a gradient descent on the least squares loss in a [[Reproducing kernel Hilbert space (definition)|reproducing kernel Hilbert space]], with the target in the unit ball of the space and sub-Gaussian label noise.

- It defines a stopping time from the data alone: the first time at which the local empirical Rademacher complexity of the kernel at scale $1/\sqrt{E_t}$ exceeds $(2\mathrm{e}\sigma E_t)^{-1}$, less one, where $E_t$ is the running sum of the step sizes up to iteration $t$ (Eqs. (12)-(15); the source writes the running sum as `\eta_t`). The rule uses the empirical eigenvalues and an estimate of the noise variance, and no hold-out or cross-validation data.
- For any valid step-size sequence, with high probability the empirical squared error decreases up to the stopping time, is at most $12\widehat\varepsilon_n^2$ there, and has a lower bound for every later iteration (Theorem 1). Here $\widehat\varepsilon_n$ is the critical empirical radius of the kernel class.
- Under random design the squared $L^2(\mathbb{P})$ error at the stopping time is at most $c_3$ times the square of the critical population rate, with probability at least $1-c_1\exp(-c_2 n\widehat\varepsilon_n^2)$ (Theorem 2).
- For a kernel whose eigenvalues $\mu_k$ decay as $\mu_k \leq C k^{-2\nu}$ with $\nu > 1/2$, the expected squared $L^2(\mathbb{P})$ error at the stopping time is at most $c_5(\sigma^2/n)^{2\nu/(2\nu+1)}$, the minimax rate for these classes (Corollary 1; the source writes the eigenvalues as `\lambda_k`). If the eigenvalues also satisfy $\mu_k \geq c\,(1/k)^{2\nu}$, every iterate obeys the lower bound (26) of the same corollary. For a finite-rank kernel of rank $r$ the rate is $c_5\sigma^2 r/n$ (Corollary 2).
- The same bounds, with the inverse ridge penalty in place of the running sum of step sizes, hold for [[Kernel ridge regression (definition)|kernel ridge regression]] under the same criterion for its penalty (Proposition 1), which the paper gives as the theoretical explanation of the similarity of the two solution paths.

> [!notation]
> - $E_t$ — the running sum of the learning rates up to iteration $t$, $E_t = \sum_{k=0}^{t-1} \eta_k$; the source writes it as `\eta_t`.
> - $\varepsilon$ — the scale at which the local empirical Rademacher complexity of the kernel is evaluated.
> - $\widehat\varepsilon_n$ — the critical empirical radius of the kernel class: the smallest positive solution of the inequality that the local empirical Rademacher complexity at scale $\varepsilon$ is at most $\varepsilon^2/(2\mathrm{e}\sigma)$.
> - $c_1, c_2, c_3$ — universal constants in the high-probability bound of Theorem 2.
> - $\mu_k$ — the $k$-th eigenvalue of the kernel, in decreasing order; the source writes it as `\lambda_k`.
> - $\nu$ — the exponent of the polynomial eigendecay of the kernel.
> - $C$ — the constant of the polynomial eigendecay.
> - $c$ — the constant of the decay from below in the lower bound of Corollary 1.
> - $c_5$ — a universal constant in the rate bound.
> - $r$ — the rank of a finite-rank kernel.

## Limits

- The stopping rule needs the target to belong to a known reproducing kernel Hilbert space, and needs an estimate of the noise variance; the paper says it is unclear how robust the rule is to misspecification, and that the hold-out and SURE rules it compares against are not tied to the kernel (Section 3.3).
- The guarantees are for the particular gradient update in a transformed coordinate system, stated in Eq. (9), with a bounded, non-increasing step-size sequence whose running sum diverges; they are not stated for stochastic gradients or for a network that moves its features.
- The simulations use $n$ from 10 to 300, the first-order Sobolev kernel and a piecewise-linear target (Section 3.2), and compare the rule with a hold-out rule, SURE and an oracle rule (Section 3.3).
