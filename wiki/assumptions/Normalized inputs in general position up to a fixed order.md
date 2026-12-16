---
type: assumption
summary: "The training inputs have norms bounded away from zero and infinity, and every subset of at most a fixed number of distinct inputs is linearly independent with a uniform lower bound on its smallest singular value."
axis: data
source: "[[huang2020dynamics]]"
locator: "Assumption 2.2"
review: draft
---

For a fixed integer $\chi \ge 1$, there is a constant $c > 0$ such that every training input $x_i$ satisfies

$$c < \lVert x_i \rVert_2 \le c^{-1},$$

and there is a constant $\gamma > 0$ such that for every $1 \le k \le 2\chi+1$ and any $k$ distinct training inputs $x_{i_1},\ldots,x_{i_k}$, the smallest singular value of the $d \times k$ data matrix $[x_{i_1},\ldots,x_{i_k}]$ is at least $\gamma$.

```quote
There exists a small constant ${\mathtt{c}}>0$ such that the training inputs satisfy ${\mathtt{c}}<\|x_{\alpha}\|_{2}\leqslant{\mathtt{c}}^{-1}$. For any $1\leqslant r\leqslant 2p+1$, there exists a constant ${\mathtt{c}}_{r}>0$ such that for any distinct indices $1\leqslant\alpha_{1},\alpha_{2},\cdots,\alpha_{r}\leqslant n$, the smallest singular value of the data matrix $[x_{\alpha_{1}},x_{\alpha_{2}},\cdots,x_{\alpha_{r}}]$ is at least ${\mathtt{c}}_{r}$.
```

> [!notation]
> - $\chi$ — the truncation order of the neural tangent hierarchy.
> - $c$ — the lower bound on the reciprocal input norm.
> - $\gamma$ — the uniform lower bound on the smallest singular value of up to $2\chi+1$ distinct inputs.

## Remarks

- The source says any input data can be normalized to meet the norm bounds; the second part requires that any small number of inputs are linearly independent with a uniform margin.
