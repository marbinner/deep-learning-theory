---
type: assumption
summary: "A training loss that is strictly decreasing on every bounded interval, with a bounded and Lipschitz derivative; the loss condition of the attention support vector machine analysis."
axis: objective
source: "[[tarzanagh2023transformers]]"
locator: "Assumption A"
review: draft
---

The [[Strictly decreasing loss with a bounded Lipschitz derivative]] condition (Assumption A of the source) is a condition on the training loss of a one-layer attention layer, a function of the margin. It holds when, over every bounded interval: the loss is strictly decreasing; its derivative is bounded; and its derivative is Lipschitz continuous. The source notes that this covers the logistic loss, the exponential loss and the correlation loss.

```quote
Assumption A. Over any bounded interval $[a,b]$: (i) $\ell:\mathbb{R}\rightarrow\mathbb{R}$ is strictly decreasing; (ii) The derivative $\ell^{\prime}$ is bounded as $|\ell^{\prime}(u)|\leq M_{1}$; (iii) $\ell^{\prime}$ is $M_{0}$-Lipschitz continuous. [...] Assumption A encompasses many common loss functions, e.g., logistic $\ell\left(u\right)=\log\left(1+e^{-u}\right)$, exponential $\ell\left(u\right)=e^{-u}$, and correlation $\ell(u)=-u$ losses.
```

## Remarks

- The condition restricts the objective only: it is a property of the loss as a function of the margin, not of the data or of the architecture.
- The regularized-path result of the source (Theorem 2) assumes this condition together with the uniqueness of the optimal tokens and the feasibility of the [[Attention support vector machine problem]]; feasibility is the separability condition of the problem, not linear separability of the data in the usual sense.
- The source writes the loss as $\ell$ and its argument as `u`; the wiki reserves $\ell$ for the loss on one example and $\mathcal{L}$ for the training objective, so this note states the condition in words.