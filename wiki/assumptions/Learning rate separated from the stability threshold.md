---
type: assumption
summary: The learning rate lies below the stability threshold by a fixed relative margin, at most two minus a constant over the curvature bound, and it need not be small.
axis: algorithm
source: "[[damian2021label]]"
locator: "Assumption 2"
review: draft
---

The learning rate $\eta$ is separated from the stability threshold by a fixed relative margin: there is a constant $\nu \in (0,1)$ such that

$$\eta \le \frac{2-\nu}{U},$$

where $U$ is an upper bound on the largest eigenvalue of the average outer product of the model gradients at the training inputs, a quantity that equals the largest eigenvalue of the Hessian of the training loss at a global minimizer. The learning rate may be large and may approach the threshold $2/U$; the condition does not require it to be small.

> [!notation]
> - $\nu$ — the fixed fraction by which the learning rate stays below the stability threshold.
> - $U$ — the upper bound on the largest eigenvalue of the Hessian of the training loss; the source writes it `ℓ`, the square of its Lipschitz constant `ℓ_f`.

```quote
We will define $\ell=\ell_{f}^{2}$ to be an upper bound on $\|\frac{1}{n}\sum_{i}\nabla f_{i}(\theta)\nabla f_{i}(\theta)^{T}\|_{2}$, which is equal to $\|\nabla^{2}L(\theta)\|_{2}$ at any global minimizer $\theta$. Our results extend to any learning rate $\eta\in(0,\frac{2}{\ell})$. However, they do not extend to the limit as $\eta\to\frac{2}{\ell}$. Because we still want to track the dependence on $\frac{1}{\eta}$, we do not assume $\eta$ is a fixed constant and instead assume some constant separation:

#### Assumption 2 (Learning Rate Separation) .

There exists a constant $\nu\in(0,1)$ such that $\eta\leq\frac{2-\nu}{\ell}$.
```

## Remarks

- The source writes this bound as `η ≤ (2 - ν)/ℓ`, and this wiki writes it as $\eta \le (2-\nu)/U$ because $\ell$ is the loss of one prediction in the wiki's notation.
- The source does not assume that the learning rate is constant: it may be chosen in terms of the accuracy after the batch size, and the condition only fixes how far below the threshold it lies. The condition is therefore not [[Small constant learning rate]].
- The source says its results extend to every learning rate in the interval $(0,2/U)$ and do not extend to the limit $2/U$. This condition cuts out a fixed fraction below the threshold so that the analysis can track the dependence on $1/\eta$.
- [[Edge of stability]] is the regime at and above $2/U$, which the condition excludes.
- [[Smooth model output with Lipschitz derivatives]] fixes the Lipschitz constants of the model, of which the source's `ℓ` is the square.