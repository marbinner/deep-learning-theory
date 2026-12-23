---
type: paper
title: "Path Length Bounds for Gradient Descent and Flow"
authors: [Chirag Gupta, Sivaraman Balakrishnan, Aaditya Ramdas]
year: 2021
venue: "Journal of Machine Learning Research 22(68), 1–63"
arxiv: "1908.01089"
summary: "Bounds the length of the path that gradient descent takes to a minimum. For least squares it exceeds the distance to the solution by at most a factor that grows like the square root of the logarithm of the condition number."
review: draft
---

## What it shows

Gradient descent does not go straight to a minimum. The paper asks how much longer its path is than the straight line, for several classes of objectives. The bounds below are multiples of the distance $D$ from the start to the nearest minimizer, with one exception that is named.

**Least squares (Section 2.3, Theorem 10).** The objective is $\frac{1}{2n}\lVert y-X\theta\rVert^2$, for any matrix $X$. The columns may be linearly dependent, so there may be many solutions.

- Under gradient flow the length of the whole path satisfies

$$\zeta\le\min\Bigl\{\sqrt r,\ 1+\frac{\log\kappa}{\mathrm{e}},\ 1+2.5\sqrt{\log\kappa}\Bigr\}\,D.$$

The middle bound is stated in a sharper form that uses the ratios of neighbouring eigenvalues. Remark 11 gives the form shown here. If all the positive eigenvalues but the smallest are equal, the sharper form gives $\zeta\le2D$, whatever the condition number.

- Gradient descent with a constant step of at most one over the largest eigenvalue has a path that is longer by at most $D$.
- **The logarithm is needed (Theorem 18).** For every $\kappa\ge5$ and every number $p$ of parameters there is a quadratic objective with condition number at most $\kappa$, and a start, for which the path of gradient flow has at least the length $\min\{0.7\sqrt p,\,0.45\sqrt{\log\kappa}\}\,D$. For gradient descent with half the largest step above, the paper has the same with the factors $0.5$ and $0.3$.

**Other objectives.**

- If the gradient is Lipschitz and the Polyak–Łojasiewicz inequality holds, the length is at most of the order $\sqrt\kappa\,D$ (Theorem 9). In some cases it is at least of the order $\min\{\sqrt p,\kappa^{1/4}\}\,D$, up to logarithms (Theorem 17).
- If the objective is only convex, with a Lipschitz gradient, the length is finite, at most the distance from the start to the limit of the path times a factor that grows faster than exponentially with the number of parameters (Theorem 15). For gradient flow the bound goes back to Manselli and Pucci (1991).

> [!notation]
> - $\zeta$ — the length of the whole path, from the start to the limit.
> - $D$ — the distance from the start to the nearest minimizer.
> - $r$ — the number of positive eigenvalues of the Hessian $X^\top X/n$, which is the rank of $X$.
> - $\kappa$ — the condition number: the largest eigenvalue of the Hessian divided by the smallest positive one. For the other objectives, the Lipschitz constant of the gradient divided by the constant of the Polyak–Łojasiewicz inequality.

## Limits

- The bound with $\sqrt{\log\kappa}$ is for least squares, or any other convex quadratic objective. For strongly convex objectives in general the paper has only the bound of order $\sqrt\kappa$, and does not know whether it can be improved.
- The bound is on the length of the path. The paper does not ask how many dimensions a linear space needs to stay close to the path.
- The lower bound holds for a chosen objective and a chosen start, not for every one.
- The step is constant and the gradient is exact. There is no noise and no momentum in these results.
- The paper cites work on neural networks as a motivation and proves nothing about them.

Read for this note: the fourth arXiv version, of March 2021, Sections 1 to 4 and the proofs of Theorems 10 and 18 for gradient flow. The other proofs were not checked, and the version in the journal was not compared.
