---
type: result
summary: On strongly convex smooth finite sums, SAGA with step size 1 over twice the sum of the strong-convexity constant times the sample size and the Lipschitz constant contracts the expected squared distance to a minimizer geometrically.
rigor: proved
kind: theorem
provenance: published
source: "[[defazio2014saga]]"
locator: "Theorem 1 and Corollary 1"
assumes: ["[[Every per-example loss is strongly convex]]", "[[Lipschitz gradient of the loss on every example]]", "[[SAGA]]"]
independent-of: [data, target, architecture, initialization, regime]
quantity: ["[[Squared distance to the minimizer]]"]
about: ["[[Variance reduction in deep learning]]"]
review: draft
---

Let the training objective be $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n} \ell_i(\theta)$. Suppose every per-example loss $\ell_i$ is strongly convex with constant $\mu$ ([[Every per-example loss is strongly convex]]) and has a $\Lambda$-Lipschitz gradient ([[Lipschitz gradient of the loss on every example]]), and run [[SAGA]] with step size

$$\eta = \frac{1}{2(\mu n + \Lambda)} .$$

Then for every step $k \ge 0$ and the unique minimizer $\theta^\star$,

$$\mathbb{E}\bigl[\lVert \theta_k - \theta^\star \rVert^2\bigr] \le \left(1 - \frac{\mu}{2(\mu n + \Lambda)}\right)^{k} \left[\lVert \theta_0 - \theta^\star \rVert^2 + \frac{n}{\mu n + \Lambda} \Bigl(\mathcal{L}(\theta_0) - \nabla_\theta \mathcal{L}(\theta^\star)^\top (\theta_0 - \theta^\star) - \mathcal{L}(\theta^\star)\Bigr)\right],$$

where the expectation is over all choices of the index drawn by SAGA up to step $k$. The Lyapunov function contracts at each step by the factor $1 - \mu/(2(\mu n + \Lambda))$, which yields this bound on the [[Squared distance to the minimizer|expected squared distance to the minimizer]].

```quote
#### Theorem 1 .

With $x^{*}$ the optimal solution, define the Lyapunov function $T$ as:

$$T^{k}:=T(x^{k},\{\phi_{i}^{k}\}_{i=1}^{n}):=\frac{1}{n}\sum_{i}f_{i}(\phi^{k}_{i})-f(x^{*})-\frac{1}{n}\sum_{i}\left\langle f_{i}^{\prime}(x^{*}),\phi^{k}_{i}-x^{*}\right\rangle+c\left\|x^{k}-x^{*}\right\|^{2}.$$

Then with $\gamma=\frac{1}{2(\mu n+L)}$, $c=\frac{1}{2\gamma(1-\gamma\mu)n}$, and $\kappa=\frac{1}{\gamma\mu}$, we have the following expected change in the Lyapunov function between steps of the SAGA algorithm (conditional on $T^{k}$):

$$\mathbb{E}[T^{k+1}]\leq(1-\frac{1}{\kappa})T^{k}.$$

[...]

#### Corollary 1 .

Note that $c\left\|x^{k}-x^{*}\right\|^{2}\leq T^{k}$, and therefore
by chaining the expectations, plugging in the constants explicitly and using $\mu(n-0.5)\leq\mu n$ to simplify the expression, we get:

$$\mathbb{E}\left[\left\|x^{k}-x^{*}\right\|^{2}\right]\leq\left(1-\frac{\mu}{2(\mu n+L)}\right)^{k}\left[\left\|x^{0}-x^{*}\right\|^{2}+\frac{n}{\mu n+L}\left[f(x^{0})-\left\langle f^{\prime}(x^{*}),x^{0}-x^{*}\right\rangle-f(x^{*})\right]\right].$$
```

> [!notation]
> - $\mu$ — the strong-convexity constant, the same for every per-example loss.
> - $\Lambda$ — the Lipschitz constant of the per-example gradients.
> - $\theta^\star$ — the minimizer of the strongly convex training objective.

## Proof

The source proves Theorem 1 in Section 5 with a Lyapunov function that combines the average suboptimality of the stored points with a multiple of the squared distance of the current iterate to the minimizer, and derives Corollary 1 by chaining the expectations and bounding the Lyapunov function below by that squared distance. The source writes the Lipschitz constant as $L$; the wiki writes it $\Lambda$, because $L$ is the depth of a network here.

## Remarks

- The theorem requires strong convexity of every per-example loss. The source also states a geometric rate when strong convexity holds only on average, with a worse factor, and an $O(n/k)$ rate in the non-strongly convex case (Section 2).
- The result is a statement about arbitrary finite sums of strongly convex smooth losses. It says nothing about whether the loss of a deep network satisfies its conditions: the loss of a network is generally neither convex nor convex in its parameters.
