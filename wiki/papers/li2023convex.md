---
type: paper
title: "Convex and Non-convex Optimization Under Generalized Smoothness"
authors: [Haochuan Li, Jian Qian, Yi Tian, Alexander Rakhlin, Ali Jadbabaie]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2306.01264"
doi: "10.52202/075280-1749"
summary: Bounds the curvature of an objective by any non-decreasing function of the gradient norm, and recovers the classical rates of gradient descent and its accelerated and stochastic versions.
review: draft
---

> [!notation]
> - $u$ — an argument of the function that bounds the curvature: the gradient norm at which it is evaluated.
> - $T$ — the number of steps of the method.
> - $\varepsilon$ — the accuracy sought: the largest gradient norm, or the smallest sub-optimality gap, that the method is required to reach.

## What it shows

- Defines an objective to be $\ell$-smooth when its Hessian norm at almost every point is at most $\ell$ of the norm of the gradient there, for any non-decreasing continuous $\ell$, with a second definition that bounds the change of the gradient inside a ball whose radius shrinks as the gradient grows, and shows that the two definitions are equivalent (Definitions 1 and 2, Proposition 3.2).
- Shows that a bound on the gradient along the trajectory makes the local smoothness bound act as a global one on that trajectory, giving the descent lemma of classical analysis inside a ball of fixed radius around each iterate (Lemma 3.3), and that a sub-quadratic $\ell$ bounds the gradient norm at every point of a sublevel set (Lemma 3.5, Corollary 3.6).
- Recovers the classical rate for gradient descent in the convex case with a constant step size chosen from the effective smoothness constant, and the linear rate of the strongly convex case (Theorems 4.2 and 4.3).
- Recovers the accelerated $O(1/T^2)$ rate for a modified Nesterov method on a convex objective with a sub-quadratic $\ell$, at a step size of order the inverse square of the effective smoothness constant (Theorem 4.4).
- Recovers the classical $O(1/\varepsilon^2)$ gradient complexity for gradient descent on a non-convex objective with a sub-quadratic $\ell$, and the $O(1/\varepsilon^4)$ complexity for stochastic gradient descent under unbiased gradient noise with bounded variance and no clipping (Theorems 5.2 and 5.3).
- Proves that the requirement $\ell(u) = o(u^2)$ cannot be dropped in the non-convex case: for every step size there is a $(2,L_0,L_2)$-smooth function and an initialization on which gradient descent either fails to reach a one-stationary point or needs exponentially many steps in $L_2$ times the initial gap (Theorem 5.4).
- Reports that its constant step sizes are chosen from the effective smoothness constant, which depends on the initial sub-optimality gap, and so reconciles its results with the lower bounds of Zhang et al. (2019) and Wang et al. (2022) that were read as requiring adaptive step sizes (Section 5.3).

## Limits

- The theorems are about abstract objectives and are not stated for any network: nothing in the paper shows that the objective of a trained network meets the condition, and the class of examples it lists is univariate (Table 2, Section 3.1.3).
- The step sizes are set from the constants of the condition and from the initial gap, so the results are statements about a tuned algorithm; the paper notes that in practice the step size is tuned after fixing the loss and the initialization and so depends on the instance (Section 5.3).
- The sub-quadratic requirement is proved necessary for gradient descent in the non-convex case by its lower bound, but whether it is necessary for the accelerated method in the convex case is left open (Section 6).
- The wiki quotes the text of the arXiv version (arXiv:2306.01264); the paper itself was published in the proceedings of NeurIPS 2023, and the theorem numbers, definitions and constants this note names are those of the arXiv version.
