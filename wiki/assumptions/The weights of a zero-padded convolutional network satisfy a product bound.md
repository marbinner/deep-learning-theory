---
type: assumption
summary: "The weights of the zero-padded convolutional network satisfy a product bound: the product over the layers of the layer norms, times the norm of the output weights, is at most M."
axis: architecture
source: "[[yang2024rates]]"
locator: "Section 2, equation (3) and the class that follows it"
review: draft
---

The weights of the network satisfy the product bound

$$\kappa(\theta) := \lVert w^{(L)} \rVert_1 \prod_{\ell=0}^{L-1} \left( N^{(\ell)} \lor 1 \right) \le M,$$

where $N^{(\ell)}$ is the norm of layer $\ell$'s weights and bias — the largest over output channels of the sum of the absolute values of the filter entries plus the absolute value of the bias — $\lVert w^{(L)} \rVert_1$ is the sum of the absolute values of the output weights, and $M \ge 0$ is the bound. The class of networks that meet the bound is written $\mathcal{CNN}(s, J, L, M)$: filter size $s$, $J$ channels, depth $L$.

> [!notation]
> - $\kappa(\theta)$ — the weight constraint of the source: the product over the layers of the layer norms, times the norm of the output weights.
> - $N^{(\ell)}$ — the norm of layer $\ell$'s weights and bias: the largest over output channels of the sum of the absolute values of the filter entries plus the absolute value of the bias. The source writes it as the norm of the pair of the layer's filter matrix and bias vector.
> - $\mathcal{CNN}$ — the class of zero-padded convolutional networks of filter size $s$, $J$ channels and depth $L$ whose weights meet the bound $\kappa(\theta) \le M$.
> - $M$ — the bound on the weight constraint $\kappa(\theta)$.
> - $J$ — the number of channels of the convolutional layers.
> - $s$ — the filter size of the convolutional layers, an integer with $2 \le s \le d$.

```quote
Following the idea of [2], we define a constraint on the weights as follows

$$\kappa({\boldsymbol{\theta}}):=\|{\boldsymbol{w}}^{(L)}\|_{1}\prod_{\ell=0}^{L-1}\left(\|({\boldsymbol{w}}^{(\ell)},{\boldsymbol{b}}^{(\ell)})\|\lor 1\right).$$

For any $M\geq 0$, we denote the function class consisting of wights constrained CNNs by

$$\mathcal{CNN}(s,J,L,M):=\left\{f_{\boldsymbol{\theta}}\in\mathcal{CNN}(s,J,L):\kappa({\boldsymbol{\theta}})\leq M\right\}.$$
```

## Remarks

- The bound is a product over layers, not a bound on each weight: one layer may carry large weights if another carries small ones, and the product is what controls the size of the network's output, by the inequality of equation (2) of the source: the supremum norm of the layer's output is at most the layer norm times the supremum norm of its input, or of $1$ when the input is smaller.
- The condition is on the architecture and its weights together: it restricts the hypothesis class the estimator ranges over, and the approximation and learning results that cite it state the bound as part of the class.
- The source notes that under a weight constraint one can only get the slow approximation rate, while unconstrained networks reach super-convergence rates by bit extraction (Section 2.1); the bound is what makes the covering-number estimate of Theorem 7 sharp.
- A network whose weights are each bounded by $B$ meets the bound with $M \lesssim B^L$; the bound is weakest when $M$ grows polynomially in the depth, which is the regime the source's theorems use.