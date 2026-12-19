---
type: result
summary: On realizable data with more parameters than samples and a loss with a unique finite root, gradient descent converges to the interpolator closest to the initialization, whatever the step size, and from zero initialization also the momentum.
rigor: proved
kind: theorem
provenance: published
source: "[[gunasekar2018characterizing]]"
locator: "Section 2.1"
assumes: ["[[Linear predictor]]", "[[Realizable training data]]", "[[More parameters than samples]]", "[[Loss with a unique finite root]]", "[[Gradient descent (definition)]]", "[[No explicit regularization]]", "[[Infinite training time]]", "[[Convergence to a global minimum that fits the data]]"]
independent-of: [target]
shows: ["[[Implicit bias]]"]
about: ["[[Implicit bias of momentum]]"]
review: draft
---

Let the data be [[realizable training data]]: some [[linear predictor]] fits every example exactly, so the training loss is $\mathcal{L}(w) = \sum_{i=1}^{n} \ell(w^\top x_i, y_i)$ and its set of global minima is $\mathcal{G} = \{w : \forall i,\; w^\top x_i = y_i\}$. The source states the result in the underdetermined case, with more parameters than samples: under these conditions the optimization problem is underdetermined and has multiple global minima, and this is the setting of the section. The argument below works for any realizable data, but the paper states it under that condition. Let the loss have a [[loss with a unique finite root]], so $\mathcal{G}$ is the same set for every loss in the family and the algorithm, not the loss, chooses among its elements. Run [[Gradient descent (definition)|gradient descent]] on $\mathcal{L}$ with any step-size sequence $\{\eta_t\}$ and any initialization $w_0$. If the iterates converge to a point that fits the data, then they converge to the interpolator closest to the initialization in Euclidean distance,

$$w_\infty = \arg\min_{w \in \mathcal{G}} \lVert w - w_0 \rVert_2 ,$$

whatever the step-size sequence: the gradients $\nabla \mathcal{L}(w)$ lie in $\operatorname{span}\{x_1, \dots, x_n\}$ for every $w$, so the iterates stay in the affine manifold $w_0 + \operatorname{span}\{x_1, \dots, x_n\}$, which meets $\mathcal{G}$ in one point. The same argument covers instance-wise stochastic gradients, and, from zero initialization, the generic momentum and acceleration updates of equation (3) of the source, which include Nesterov's acceleration and Polyak's heavy ball; for these losses the paper states that the implicit bias of gradient descent then depends only on the initialization, and not on the step size, the momentum or the mini-batch size.

```quote
If ${w_{(t)}}$ minimizes the empirical loss in eq. (1), then the iterates converge to the unique global minimum that is closest to initialization ${w_{(0)}}$ in $\ell_{2}$ distance, i.e., ${w_{(t)}}\to\argmin_{w\in\mathcal{G}}\|w-{w_{(0)}}\|_{2}$.[...] Moreover, when initialized with ${w_{(0)}}=0$, the implicit bias characterization also extends to the following generic momentum and acceleration based updates,[...] For losses with a unique finite root, the implicit bias of gradient descent therefore depends only on the initialization and not on the step-size or momentum or mini-batch size.
```

> [!notation]
> - $w_\infty$ — the limit of the gradient descent iterates.
> - $\operatorname{span}$ — the set of all linear combinations of the vectors it is applied to.

## Proof

In the source, Section 2.1. The proof observes that the gradients of $\mathcal{L}$ are always constrained to the fixed subspace spanned by the data, so the iterates are confined to the affine manifold $w_0 + \operatorname{span}\{x_1, \dots, x_n\}$, which contains exactly one point of $\mathcal{G}$; within it the loss has a unique minimum, which the closest interpolator is.

## Remarks

- On [[Implicit bias of momentum]]: the open question asks, for nonlinear regression tasks, whether gradient descent with and without momentum select different interpolants at matched effective step size; this theorem gives the closest-interpolator selection on the linear side of that comparison at zero initialization, where the momentum runs start at rest: for realizable data, a [[Linear predictor]] and a [[loss with a unique finite root]], the generic momentum and acceleration updates of equation (3) of the source — including Nesterov's acceleration and Polyak's heavy ball — that converge to a global minimum converge, from zero initialization, to the same closest interpolator $w_\infty = \arg\min_{w \in \mathcal{G}} \lVert w - w_0 \rVert_2$ as gradient descent, whatever the step size and the momentum parameters; the paper states that for these losses the implicit bias then depends only on the initialization, and not on the step size, the momentum or the mini-batch size, so on this linear realizable setting the momentum runs select the same finite interpolant as the gradient descent runs.
- This is the theorem that answers the question of [[Step size and solution selection]] in the negative for gradient descent: with a unique finite root, two step sizes from the same initialization reach the same limit; the paper states that the same holds for momentum and mini-batch size.
- The statement needs the iterates to converge to a global minimum, as [[Convergence to a global minimum that fits the data]] says; the paper does not prove convergence for every step-size sequence.
- The characterization fails outside this family: steepest descent with respect to the $\ell_{4/3}$ norm converges to a global minimum that depends on the step size even as the step size goes to zero (Example 5 of [[gunasekar2018characterizing]]), mirror descent with primal momentum reaches different limits for different momentum parameters (Example 3), natural gradient descent with a finite first step reaches different limits at different step sizes (Example 4), and AdaGrad's limit direction depends on the initialization and the step size (Theorem 7).
- With a non-realizable dataset the training loss has no zero and the iterates need not converge to any interpolator. For least squares from zero initialization and step sizes $0 < t \leq 1/\lambda_{\max}(X^\top X)$, [[hastie2022surprises]] shows in its interpolating setting that the limit is the minimum-norm least squares solution (Proposition 1), which is the characterization the closest interpolator reduces to at zero initialization.