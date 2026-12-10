---
type: paper
title: "Norm-Based Capacity Control in Neural Networks"
authors: [Behnam Neyshabur, Ryota Tomioka, Nathan Srebro]
year: 2015
venue: "Proceedings of the 28th Conference on Learning Theory (COLT 2015), PMLR 40:1376-1401"
arxiv: "1503.00036"
summary: Capacity, convexity and generalization bounds for norm-constrained feed-forward networks, through group-norm, path-norm and per-unit norms of the weights.
review: draft
---

## What it shows

> [!notation]
> - $q$ — the exponent of the $\ell_q$ norm taken over the units and the layers in the group norm; the source writes `q` for it.
> - $\gamma$ — the upper bound on the group norm of the network; the source writes `$\gamma$` for it.
> - $\mu$ — the upper bound on the overall group norm of the network, the $\ell_q$ norm over the layers of the $\ell_p$ norms of the weights entering each unit; the source writes `$\mu$` for it.
> - $p^\star$ — the conjugate exponent of the source's `p`, with $1/p^\star + 1/p = 1$; the source writes `$p^{*}$`.

This note writes the wiki's symbols where the source writes others: the source writes `m` examples, `D` for the input dimension, `H` for the width and `d` for the depth, where this note writes $n$, $d$, $m$ and $L$; and the source writes `p` and `q` for the exponents of the norms, where the wiki reserves `$p$` for the number of trainable parameters.

- Defines two group-norm regularizers of the weights of a feed-forward network and studies the hypothesis classes they constrain: the overall group norm $\mu_{p,q}$, the $\ell_q$ norm, over the nodes, of the $\ell_p$ norms of the incoming weights of each node (equation (3) of the source), and for a layered network the layer-wise group norm $\gamma_{p,q}(W) = \prod_k \lVert W_k \rVert_{p,q}$, which aggregates the layers by multiplication instead of summation; for ReLU networks the two are equivalent after rescaling the layers (Claim 1 of the source). See [[A group-norm bound controls the Rademacher complexity of a ReLU network class]].
- Theorem 1 bounds the [[Rademacher complexity (definition)]] of the class of depth-$L$ ReLU networks of width at most $m$ whose layer-wise group norm is at most $\gamma$: it is at most $\gamma (2m^{[1/p^\star-1/q]_+})^{L-1}$ times the Rademacher complexity of $d$-dimensional linear predictors with unit $\ell_p$ norm, and so at most $\gamma (2m^{[1/p^\star-1/q]_+})^{L-1} \sqrt{\min\{p^\star, 4\log(2d)\}\max_i\lVert x_i \rVert_{p^\star}^2/n}$, the second inequality for $1 \le p \le 2$. See [[A group-norm bound controls the Rademacher complexity of a ReLU network class]].
- Shows by shattering ($n = 2^{d}$ points $\{\pm 1\}^{d}$ with unit margin, Theorem 3) that the sample complexity of the class is at least $\tilde\Omega(\sqrt{\gamma})$ for any depth and any $p, q$ when the layer-wise group norm is bounded, that the dependence on the width $m$ in Theorem 1 is unavoidable when $1/p + 1/q < 1$, and that controlling the overall group norm $\mu$ of equation (3) gives a sample complexity of at least $\Omega(\mu^{L/2}/\log\mu)$, exponentially dependent on the depth.
- Shows that for layered graphs and any $p \ge 1$ the path norm of the computed function equals the per-unit group norm, `$\phi^{L,m}_p(f) = \gamma_{p,\infty}^{L,m}(f)$` (Theorem 5), so the path norm is the capacity measure the rescaling invariance of ReLU networks suggests; Corollary 7 bounds the [[Rademacher complexity (definition)]] of the class of depth-$L$ ReLU networks on any graph whose $\ell_1$ path norm is at most `$\phi$` by `$\sqrt{4^{L-1}\phi^2 \cdot 4\log(2d)\sup_i\lVert x_i \rVert_\infty^2/n}$`, width-independent.
- Shows that the class of networks with bounded group norm is convex when $1/q \le (1 - 1/p)/(L-1)$ (Theorem 4), and that for two-layer networks the class with bounded overall $\ell_2$ norm equals, up to a factor of 2, the class of "convex neural nets" of Bengio et al. (2005) with $\ell_2$-constrained first-layer units and $\ell_1$-regularized output layer (Theorem 10).
- Proposes path regularization, the sum over all paths from input to output of the product of the absolute values of the weights along the path, as a regularizer attuned to the rescaling invariance of ReLU networks, and shows for layered graphs that it equals the per-unit group norm $\gamma_{p,\infty}$ of the computed function (Theorem 5).

## Limits

- The paper is theoretical: it reports no experiments. The bounds are for the hypothesis classes defined by the norms and say nothing about what a training algorithm returns or about the solutions it finds.
- The Rademacher bounds hold for fixed norm-constrained classes; the paper does not measure the Rademacher complexity of any trained network. [[dziugaite2017computing]] later computed the path-norm bound on SGD solutions of two-layer ReLU networks and found it vacuous, even with an optimistic choice of the constant in the error bound.
- The bound of Theorem 1 grows with the depth $L$ through the factor $(2m^{[1/p^\star-1/q]_+})^{L-1}$; only the $p=1$ specialization (Corollary 7) is width-independent, and the paper notes this limitation where it derives it.