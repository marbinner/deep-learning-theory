---
type: paper
title: "When Does SGD Learn a Single Neuron beyond Gaussian Inputs?"
authors: [Robin Young]
year: 2026
venue: "Accepted at AAAI 2027 (arXiv preprint)"
arxiv: "2612.11027"
summary: Studies when one-pass spherical SGD recovers the direction of a single-index target beyond Gaussian inputs, finding that spread targets are learned at the Gaussian rate under any product law.
review: draft
---

## What it shows

> [!notation]
> - $v$ — the projection of the input on the target direction, $v = v_\star^\top x$.
> - $u$ — the projection of the input on the parameter, the first argument of the expectation.
> - $w^\star$ — the direction of the target: the unit vector whose projection on the input the labels depend on.
> - $c_1^\star$ — the generalized first Hermite coefficient of the link, $\mathbb{E}[v\,\varphi(v)]$.
> - $\rho$ — the correlation between the parameter of the learner and the direction of the target.
> - $c$ — the constant in the learning rate $\eta = c/d$ of the source's analyses.
> - $T$ — the number of steps of the source's training runs.
> - $e$ — the one-coordinate target: the direction of the target on the first coordinate.
> - $\varepsilon$ — the tolerance on the mean squared error to the target.
> - $\mathrm{polylog}$ — a quantity that grows no faster than a polynomial of the logarithm of its argument.

- Studies one-pass online SGD on the unit sphere, with the spherical projection, on a single-index target $y = \sigma(\langle w^\star, x\rangle)$ whose inputs have independent, mean-zero, unit-variance, bounded coordinates, and whose activation is smooth with bounded weighted derivatives and either strictly increasing or with $\inf\mathbb{E}[\sigma'(u)\sigma'(v)] > 0$ (Assumptions 1 and 2); the target direction is the "single neuron" the title names.
- Proves that the learning signal $S(w, w^\star)$ (the drift of the correlation with the target) of any two directions differs from its Gaussian value by a term that cancels exactly, component by component, whenever the input law is a product law and one of the two directions is incoherent (Lemma 2), and that the signal of a delocalized pair is therefore the Gaussian one up to a weighted Lindeberg bound (Lemma 3).
- Proves that the iterates of spherical SGD stay incoherent, $\lVert w_t \rVert_\infty \le \tilde O(\sqrt{\log d / d})$ over $T = \Theta(d)$ steps, which settles the incoherence conjecture (Conjecture 4.18) of Bruna et al. 2023 for spherical SGD under product laws and spread targets (Lemma 4 and Corollary 1; the coordinate bound of Lemma 4 holds for arbitrary targets, and Corollary 1(i), the bound that matches the conjecture, needs a spread target).
- Proves that a single-index target whose direction is spread — its largest coordinate at most a constant over the square root of the dimension — is learned by spherical online SGD in $\tilde O(d)$ steps at the Gaussian rate under any product law with independent, mean-zero, unit-variance bounded coordinates (extended to sub-Gaussian and $p>4$-moment coordinates), with one fresh sample per step, so that $n = O(d\,\mathrm{polylog}(d/\varepsilon))$ samples suffice (Theorem 1; the source writes the spread constant `B`, which this wiki keeps for the batch size, so the condition is named by [[Spread target direction]]).
- Proves that for symmetric input laws a target that is $\ell_4$-incoherent, $\lVert w^\star \rVert_4^4 \le c_0$, is learned at the Gaussian rate (Theorem 2), that the first Hermite coefficient $c_1^\star$ of the link is automatically positive under any product law with finite fourth moment (Lemma 5), and that for general laws the signal keeps the right sign up to a trade-off between the target's skewness and its spread (Theorem 3).
- Constructs, for the one-coordinate target $w^\star = e_1$ on Rademacher inputs, a smooth strictly increasing activation for which the learning signal changes sign on a band of correlations and spherical online SGD is expelled from the target (Proposition 2), and proves that the failure needs a bump-concentrated derivative: every nondecreasing convex activation, including ReLU, keeps the signal negative on the whole band and restores learnability at the Gaussian rate (Theorem 4).
- Conjectures that for symmetric product laws every strictly monotone convex activation keeps the signal negative on the whole band (Conjecture 1), and verifies each theorem numerically at finite dimension, including heavy-tailed Student-$t$ inputs (Appendices H and I).

## Limits

- The analysis is one-pass spherical online SGD with a fresh sample at every step, learning rate $\eta = c/d$ and $T = \Theta(d)$ steps; the paper leaves other algorithms and other time scales open.
- The results for general (asymmetric) product laws are stated uniformly over explicit classes of pairs of directions through the spread and $\ell_4$ parameters, not as functions of the correlation alone: the signal is a function of the pair $(w, w^\star)$ and already at $d = 2$ there are orthonormal pairs with equal correlation and different signals (Section 3).
- The construction of Proposition 2 needs a smooth activation whose derivative is concentrated in a bump; it does not extend to convex activations, which Theorem 4 rules out, and the paper reports no numerical failure with standard activations.
- The extensions to sub-Gaussian and heavy-tailed inputs (Propositions H.2 and H.3) need moments of order $p > 4$; the main text assumes bounded coordinates.