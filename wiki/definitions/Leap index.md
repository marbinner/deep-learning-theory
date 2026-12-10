---
type: definition
kind: quantity
summary: The first degree at which the target's Hermite expansion does not vanish, the degree whose features a first gradient step can learn.
source: "[[dandi2023how]]"
locator: "Definition 3"
models: ["[[Multi-index models]]"]
review: draft
---

Let the target be a square-integrable function of a standard Gaussian input, with a component $C_k$ of each degree $k$ in its Hermite expansion: the projection of the target onto the Hermite polynomials of that degree. The **leap index** of the target is the first degree at which this component does not vanish, the degree-zero component included:

$$q = \min\{k \ge 0 : C_k \ne 0\}.$$

The source assumes $q \ge 1$, which is the statement that the target has zero mean; the two results below carry that assumption. For a single-index target with zero mean it is the degree of the first non-zero Hermite coefficient of the link, which is the [[Information exponent (definition)|information exponent]]. For a [[Multi-index model (definition)|multi-index target]] the component of degree $q$ is a tensor of order $q$ on the index subspace, and its leading singular vectors lie in that subspace.

```quote
Since the input data is Gaussian $\bm{z}\sim\mathcal{N}(0,I_{d})$, the target function admits a decomposition in terms of the Hermite decomposition (see Definition 1). We define the leap index of the target function $f^{\star}$ as the first integer $\ell>0$ such that $C_{\ell}^{\star}=C_{\ell}(f^{\star})\neq 0$:

$$\displaystyle\ell=\min\{j\in\mathbb{N}:\langle f^{\star},\mathcal{H}_{j}\rangle_{\gamma}\neq 0\}$$

For single-index models, the above definition reduces to Information Exponent defined in Ben Arous et al. (2021).
```

> [!notation]
> - $q$ — the leap index of the target.
> - $C_k$ — the degree-$k$ component of the target in its Hermite expansion, a tensor of order $k$.

## Remarks

- The leap index is the degree of the first term of the target that a first gradient step can pick up: the step correlates the first-layer weights with the labels, and the first component of the labels that produces a non-vanishing correlation with a random weight is the one at degree $q$. A target with $q \ge 1$ therefore needs a batch of the order of $d^q$ for the step to learn anything, which is what [[One gradient step learns a leap-index subspace when the batch reaches the dimension to the leap index]] and [[One gradient step learns no target direction below a batch of the dimension to the leap index]] state.
- The source writes the leap index as `\ell` and its expansion in the Hermite tensors of the whole input; this note writes it $q$, because $\ell$ is the loss and $\kappa$ the information exponent in this wiki's notation, and it writes the component of one degree rather than the tensor. The source's `\mathbb{N}` includes 0, while this wiki's $\mathbb{N}$ is the positive integers, so the definition is written over $k \ge 0$.
- For a single-index target with zero mean, the component of degree $k$ is the $k$-th Hermite coefficient of the link times the $k$-th Hermite polynomial of the index, so the leap index is the degree of the first non-zero coefficient, which is the [[Information exponent (definition)|information exponent]].
