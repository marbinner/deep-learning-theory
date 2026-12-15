---
type: assumption
summary: The product over the layers of the induced infinity norm of each layer's weights and bias, each factor taken at least as one, times the induced infinity norm of the output matrix, is at most a fixed budget.
axis: architecture
source: "[[jiao2023approximation]]"
locator: "Section 2, equation (2.4) and the class NN(W, L, K) that follows it"
review: draft
---

The network's weights satisfy the product bound

$$\kappa(\theta) := \lVert A_L \rVert \prod_{\ell=0}^{L-1} \max\{\lVert (A_\ell, b_\ell) \rVert, 1\} \le \kappa_\star,$$

where $\lVert A \rVert$ is the operator norm induced by the infinity norm on the input and output — the largest absolute row sum of the entries of $A$ — $(A_\ell, b_\ell)$ is the pair of the weights and bias of layer $\ell$, each factor is taken at least as one, and $\kappa_\star \ge 1$ is the budget. The class of [[Rectified linear activation|ReLU]] networks of width $W$ and depth $L$ that meet the bound is written `NN(W, L, K)` in the source: the zero-padded form of equation (2.2) of the source, in which the bias of each layer sits in the last column of the layer's matrix.

```quote
Hence, we define the norm constrained neural network $\mathcal{N}\mathcal{N}(W,L,K)$ as the set of functions $\phi_{\theta}\in\mathcal{N}\mathcal{N}(W,L)$ of the form (2.1) that satisfies the following norm constraint on the weights $$\kappa(\theta):=\|A_{L}\|\prod_{\ell=0}^{L-1}\max\{\|(A_{\ell},{\bm{b}}_{\ell})\|,1\}\leq K.$$
```

> [!notation]
> - $\kappa(\theta)$ — the norm constraint of the source: the norm of the output matrix times the product over the layers of the norms of the layer's weights and bias, each taken at least as one.
> - $A_\ell$ — the weight matrix of layer $\ell$; $b_\ell$ its bias vector; $A_L$ the output matrix.
> - $\kappa_\star$ — the budget on $\kappa(\theta)$; the wiki reserves $K$ for a kernel, and the source writes the constraint with the Greek letter kappa and the class of constrained networks with script letters N.

## Remarks

- The norm of each layer is the induced infinity norm, the largest absolute row sum of the weights and bias together; the source considers only this norm and lists other norms as future work (Section 5).
- Since the rectified linear activation is 1-Lipschitz, every network of the class is $\kappa_\star$-Lipschitz in the infinity norm of the input, so the condition bounds the sensitivity of the network to perturbations of the input.
- The bound is on a product over layers, not on each weight: one layer may carry large weights if another carries small ones, and the budget enters the exponent of the approximation rate, not only the prefactor ([[A norm-constrained ReLU network approximates a Holder target with error of order K to the minus alpha over d plus one]]).
- It is a different condition from [[The weights satisfy a split spectral norm product bound]], which bounds a product of spectral norms of submatrices on the coordinates that can be active at once, and from [[Every layer of the network is nonexpansive]], which bounds each spectral norm by one.