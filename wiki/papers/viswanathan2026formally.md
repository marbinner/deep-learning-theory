---
type: paper
title: "Formally Verified Autoresearch for Analyzing the Expressivity of Multi-Head Attention"
authors: [Karthik Viswanathan, Plamen Dimitrov, Stefano Rocca, Sarayu Sirikonda]
year: 2026
venue: "AutoMLR Workshop at NeurIPS 2026"
arxiv: "2610.25341"
summary: 'Defines the head complexity of a Boolean function as the least number of heads of a one-layer attention-only transformer computing it, with an exact normal form and a threshold-degree lower bound strict on an explicit ten-bit function.'
review: draft
---

## What it shows

> [!notation]
> - $N$ — the number of input bits; the source writes it `n`, which this wiki gives to the number of training examples.
> - $J$ — the number of heads of the layer; the source writes it `H`, which this wiki gives to the Hessian.
> - $H^{\star}(f)$ — the head complexity of the source's function `f`: the least $J$ for which a $J$-head model of the source computes it exactly; the source writes it `H^{\ast}(f)`.
> - $\mathrm{deg}_{\pm}$ — the threshold degree of a Boolean function: the least degree of a real polynomial that has its sign on the Boolean cube; the source writes it `\deg_{\pm}`.
> - $\mathrm{PARITY}_{N}$ — the $N$-bit parity function, 1 on inputs with an odd number of ones; the source writes it `\mathrm{PARITY}`.

- Setting: a one-layer attention-only transformer with additive token and positional embeddings shared across heads, reading $N$ bits and computing one Boolean bit at a dedicated query position with a linear readout; model and head dimensions are unrestricted (Section 2).
- Theorem 1 (linear-fractional normal form): the scalar score of a $J$-head model is exactly a constant plus a sum of $J$ linear-fractional atoms, one per head, and every collection of $J$ atoms is jointly realizable; hence $H^{\star}(f)$ equals the linear-fractional complexity of the source's function (Definition 2).
- Corollary 1: $H^{\star}(f)\leq 1$ if and only if $f$ is a linear threshold function; parity is not one, so one head cannot compute it.
- Theorem 2 (threshold-degree lower bound): the threshold degree of every Boolean function is at most its head complexity — multiplying the score by the positive denominators gives a sign-representing polynomial of degree at most $H^{\star}$.
- Theorem 3 (strict separation): an explicit ten-bit function has $\deg_{\pm}=2<3\leq H^{\star}$, so the threshold degree does not characterize head complexity.
- Theorem 5 (exact symmetric characterization) with Corollary 2: for a symmetric function, $H^{\star}(f)$ equals the number of value changes between consecutive Hamming-weight levels — positional embeddings do not lower it — and $H^{\star}(\mathrm{PARITY}_{N})=N$ for every $N\geq 1$.
- Concurrent work agreement: Hsu and Xu ([[hsuxu2026attention]]) independently obtain the exact symmetric characterization in a model without positional embeddings (Appendix C).
- Every theorem is formalized in Lean 4 with Mathlib; the theorems were derived by a frontier model in an agentic sandbox under acceptance criteria, and the ten-bit separation was found by a counterexample search the authors initiated (Section 3).

## Limits

- The results are for the exact-computation model of Section 2 — one layer, attention-only, Boolean input, linear readout — not for trained transformers or for approximation; the paper says its results are an initial step toward an architecture-aware probe of trained models.
- The threshold-degree bound is not tight in general (Theorem 3), and for nonsymmetric functions $H^{\star}$ is not characterized: the exact characterization covers symmetric functions only.
- The paper's only universal bound for $H^{\star}$ is Theorem 4's $H^{\star}(f)\leq 2^{N}-1$, from weighted-sum interpolation with $\lambda_{i}=2^{i-1}$; the paper says nothing about what happens with multiple layers.
