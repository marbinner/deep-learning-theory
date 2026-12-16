---
type: paper
title: "How Two-Layer Neural Networks Learn, One (Giant) Step at a Time"
authors: [Yatin Dandi, Florent Krzakala, Bruno Loureiro, Luca Pesce, Ludovic Stephan]
year: 2024
venue: "Journal of Machine Learning Research 25 (2004): 1-65"
arxiv: "2305.18270"
summary: Shows that one large gradient step on the first layer aligns with the target's index subspace once the batch reaches the dimension to the leap index, and none of it below that batch size.
review: draft
---

## What it shows

- Sets the problem on standard Gaussian inputs with a target that depends on $r$ orthonormal directions (Assumption 1), a two-layer network of width $m$, and a two-step training procedure: full-batch gradient steps on the first layer with a fresh batch at each step, then ridge regression on the second layer over an independent batch (Assumption 2).
- Defines the leap index of the target as the first degree at which its Hermite tensor does not vanish (Definition 3), which reduces to the [[Information exponent (definition)|information exponent]] for a single-index target.
- Proves the negative side: if the batch is $n = O(d^{q - \delta})$ for some $\delta > 0$, then with high probability every neuron's projection onto the target's index subspace is a vanishing fraction of its weight, of order $\mathrm{polylog}(d)/d^{(1 \wedge \delta)/2}$, so that for $\delta > 1$ the step does not improve on the random features at initialization (Theorem 4).
- Proves the positive side: if the activation's $q$-th Hermite coefficient is non-zero and the learning rate is $\eta = m\, d^{(q-1)/2}$, then for $n = \Omega(d^q)$ every neuron keeps a non-vanishing fraction of its weight in the target's index subspace, the projections lie in the subspace spanned by the leading singular vectors of the target's degree-$q$ component up to an error of order $\mathrm{polylog}(d)/\sqrt{d}$, and a width at least the number of those singular vectors is enough for the projections to span it (Theorem 5).
- Proves that each further step with a batch $n = \Theta(d)$ adds the directions that are linearly connected to those already learned, in the sense of a nested sequence of subspaces built from the target conditioned on the learned subspace (Theorem 7, under the staircase condition of Definition 6 and the polynomial activations and targets of Assumption 3), so that a staircase target is learned with $O(1)$ steps at $n = \Theta(d)$.
- Bounds the generalization error from below by the part of the target that depends on the directions the first layer did not learn: for a width that stays bounded, no second layer reaches below the variance of the target conditioned on the learned subspace (Proposition 8), and in the proportional regime $n, m = \Theta(d)$ one step of gradient descent has the same generalization error as a linear model on the conditional feature map, so only the linear component of the target in the orthogonal directions is learned (Theorem 10, Corollary 11). A conjecture extends this to polynomial widths and sample sizes (Conjecture 3.5).
- Reports simulations of the first-layer specialisation, of the error against the batch size, and of the staircase learning over several steps (Section 2 and Appendix A).

> [!notation]
> - $r$ — the number of relevant directions of the target.
> - $q$ — the leap index of the target, the first degree at which its Hermite component does not vanish.
> - $\delta$ — the exponent by which the batch falls short of the dimension to the leap index.
> - $\mathrm{polylog}(d)$ — a polynomial in $\log d$.

## Limits

- The analysis holds for Gaussian inputs and a target that depends on a fixed number of orthonormal directions. The source says that in this model the features are isotropic, with all the structure in the data being in the target, and that kernel methods do not adapt to targets depending on low-dimensional projections, which makes the model an ideal playground for quantifying the adaptivity of neural networks in the feature-learning regime (Section 1).
- The first and second layers are trained on separate data: the second layer is fitted on an independent batch by ridge regression, and for several steps a fresh batch is drawn at each step. The source assumes the resampling of the second layer's own batch for convenience and expects the general picture to hold without resampling at a slightly worse sample complexity, without proving it (Section 3.2).
- The generalization statements are a lower bound for a bounded width (Proposition 8), an equivalence with a linear model in the proportional regime (Theorem 10), and a conjecture in between (Conjecture 3.5). The source says that the weak recovery of Theorem 5 alone does not give a vanishing generalization error, because the learned subspace may be a strict subspace of the index subspace, and that it believes the translation to perfect recovery is possible when the two coincide, with a sample size of the order of the dimension to the leap index times a factor that grows without bound and a suitable activation (Section 3.3); it defers the discussion to Section 3.5.
- Theorems 4 and 5 are proved under the technical assumptions of Appendix B: the activation has zero Gaussian mean, and the activation and the link are continuous, differentiable except on a finite set, with bounded derivatives (Assumptions 4 and 5).
- The source writes the width as `p`, the leap index as `\ell` and the number of relevant directions as `r`; this note writes the width $m$ and the leap index $q$, because $p$ is the number of parameters and $\ell$ the loss in this wiki's notation.
