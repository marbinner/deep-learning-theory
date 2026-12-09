---
type: assumption
summary: A matrix regression whose target matrix is completed from entries or linear measurements of it, by training the factors of a product of several matrices.
axis: architecture
source: "[[arora2019implicit]]"
locator: "Section 1 and Section 3"
models: ["[[Matrix factorization]]"]
review: draft
---

The task is **deep matrix factorization**: complete or sense a target matrix $T^\star$ of size $d \times d'$ from a set of observed entries $\mathcal{I}$ or from linear measurements $\langle M_i, W \rangle$, by minimizing the squared loss

$$\ell(W) = \frac{1}{2} \sum_{(i,j) \in \mathcal{I}} \left( W_{ij} - \Xi_{ij} \right)^2$$

through a parameterization of $W$ as a product of $N$ factors,

$$W = W^{(N)} W^{(N-1)} \cdots W^{(1)} ,$$

with gradient descent or gradient flow on the factors. The factorization is full-dimensional: the inner dimensions are at least $\min(d, d')$, so the parameterization imposes no rank constraint.

```quote
Next, we show that Theorem 1 — the main theoretical justification for the connection between nuclear norm and shallow matrix factorization — extends to arbitrarily deep factorizations as well. Consider gradient flow over the objective: [...] Using $W_{\mathrm{deep},\infty}(\alpha)$ to denote the product matrix obtained at the end of optimization (i.e. $W_{\mathrm{deep},\infty}(\alpha):=\lim_{t\to\infty}W_{N}(t)W_{N-1}(t)\cdots W_{1}(t)$ where $W_{j}(0)=\alpha I$ and $\dot{W_{j}}(t)=-\frac{\partial\phi}{\partial W_{j}}(W_{1}(t),\ldots,W_{N}(t))$ for $t\in{\mathbb{R}}_{\geq 0}$), a result analogous to Theorem 1 holds:
```

> [!notation]
> - $T^\star$ — the target matrix to recover; the sources write it `W^\star`.
> - $\Xi_{ij}$ — the observed value of entry $(i,j)$ of the target matrix.
> - $\mathcal{I}$ — the set of observed entries: the pairs $(i,j)$ that are observed.
> - $M_i$ — the $i$-th measurement matrix, in matrix sensing.
> - $N$ — the depth of the factorization: the number of factors.

## Remarks

- Matrix completion observes entries; matrix sensing observes inner products $\langle M_i, W \rangle$. Deep matrix factorization with $N = 2$ is the shallow factorization studied by [[gunasekar2017implicit]] for matrix sensing; $N \ge 3$ is the deep one of [[arora2019implicit]].
- The full-dimension condition matters: a factorization with a narrow inner layer constrains the rank by its architecture, and the question of this wiki is what happens when nothing constrains it.
- The sources write the product as `W_{L:1}` or `W_{N} \cdots W_{1}`, the depth as `L` or `N`, and the observed entries as `\Omega` with values `b_{ij}` and the target as `W^\star`; this wiki writes them $\mathcal{I}$, $\Xi_{ij}$ and $T^\star$, reserving $\Omega$ for orders of growth, $b$ for biases and $W$ for layer weights.
