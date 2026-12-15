---
type: assumption
summary: The learning rate is the constant of the source proportional to the number of clusters over the sample size, over the squared norm of the cluster-center matrix.
axis: algorithm
source: "[[li2019gradient]]"
locator: "Theorem 2.2"
review: draft
---

The learning rate of the gradient descent is the constant

$$\eta = \bar c_\Gamma \frac{N_{\mathrm{cl}}}{n} \frac{1}{\lVert C \rVert^2},$$

where $N_{\mathrm{cl}}$ is the number of clusters, $n$ the sample size, $C$ the matrix of the cluster centers, $\lVert C \rVert$ its largest singular value, and $\bar c_\Gamma$ a constant that depends on the bound $\Gamma$ on the activation and its first two derivatives. The learning rate does not depend on the width of the network.

```quote
Starting from an initial weight matrix $\bm{W}_{0}$ with i.i.d. $\mathcal{N}(0,1)$ entries, run gradient descent updates $\bm{W}_{\tau+1}=\bm{W}_{\tau}-\eta\nabla\mathcal{L}(\bm{W}_{\tau})$ on the least-squares loss (1.3) with step size $\eta=\bar{c}_{\Gamma}\frac{K}{n}\frac{1}{\left\|\bm{C}\right\|^{2}}$.
```

> [!notation]
> - $\bar c_\Gamma$ — a constant that depends on $\Gamma$ only.
> - $\Gamma$ — the bound on the activation and its first two derivatives.
> - $C$ — the matrix of the cluster centers: the $N_{\mathrm{cl}} \times d$ matrix whose rows are the centers $c_1, \dots, c_{N_{\mathrm{cl}}}$ of [[Clusterable inputs with separated class labels]].

## Remarks

- With this learning rate the source's stopping time is $t_{\mathrm{stop}} = c_\Gamma \lVert C \rVert^2 / \lambda_{\min}(C)$ steps, at most of order $N_{\mathrm{cl}}$ and typically $\max(1, N_{\mathrm{cl}}/d)$ up to condition numbers (Section 2 of [[li2019gradient]]), where $\lambda_{\min}(C)$ is the smallest eigenvalue of the neural net cluster covariance of [[li2019gradient]].
- The condition is one constant, not an order of magnitude: the source fixes $\eta$ to this value in its theorem, and this note records that value.
- This is not [[Constant step size below the stability threshold]]: the source does not bound the step by the curvature of the objective; the value it fixes is small enough for its proof, and this note records what the source states.