---
type: paper
title: "Depth Separation for Neural Networks under Gaussian Measure"
authors: [Cynthia Bortolotto, Francisco Ganacim, Roberto I. Oliveira]
year: 2026
venue:
arxiv: "2610.28800"
doi:
summary: Proves an exponential width separation between depth-2 and depth-3 ReLU networks for a radial sine target in L2 of the standard Gaussian measure, with bounded parameters.
review: draft
---

## What it shows

- If a radial function in $L^2(\gamma^d)$ has Hermite mass $A$ above degree $n_0$, then approximating it in $L^2(\gamma^d)$ by $r$ ridge functions with $L^2(\gamma)$ norms at most $M$, to squared error at most $A^2/2$, needs $r\ge A/(4M\sqrt{\kappa_{n_0}})$ (Theorem 1.1).
- For the radial target $F_d(x)=\sin(4\pi\sqrt{d}\lVert x\rVert^2)$ on $\mathbb{R}^d$ under the standard Gaussian measure, every depth-2 ReLU network whose parameters are bounded by `B_{d,\epsilon}` with $B_{d,\varepsilon}$ proportional to $d+\log(1/\varepsilon)$ and whose $L^2$ error is at most $\varepsilon$ has width $\Omega(2^{d/4}/(d+\log(1/\varepsilon))^2)$ (Corollary 1.4(i)).
- The same target is approximated to $L^2$ error $\varepsilon$ by a depth-3 ReLU network with parameter bound $O(d+\log(1/\varepsilon))$ and width $O(d^{5/2}(d+\log(1/\varepsilon))/\varepsilon)$ (Theorem 1.3(ii) and Corollary 1.4(ii)).
- All theorems, lemmas, propositions and corollaries are verified in Lean 4 (Abstract and Section 6).

> [!notation]
> - $F_d$ — the radial sine target on $\mathbb{R}^d$.
> - $\gamma$ — the one-dimensional standard Gaussian measure on $\mathbb{R}$.
> - $r$ — the number of ridge functions in the approximation.
> - $M$ — the bound on the $L^2(\gamma)$ norm of each ridge function.
> - $A$ — the Hermite mass above degree $n_0$ in Theorem 1.1.
> - $n_0$ — the Hermite degree above which the mass is taken.
> - $\kappa_{n_0}$ — the constant in the ridge lower bound of Theorem 1.1; the source writes it `K_{n_0}`.
> - $\varepsilon$ — the $L^2(\gamma^d)$ approximation accuracy; the source writes it `\epsilon`.

## Limits

- The separations are with real-valued parameters bounded by `B_{d,\epsilon}`, which grows with the dimension and the inverse accuracy; the paper does not quantize the weights or round the intermediate activations to a fixed number of bits.
- The probability measure is the standard Gaussian measure on unbounded $\mathbb{R}^d$, not the uniform measure on the unit cube, and the approximation error is in $L^2$ of that measure.
- The depth-2 lower bound holds only for parameters bounded by `B_{d,\epsilon}` and for even $d$ above a threshold; it does not rule out narrow depth-2 networks with larger weights.
