---
type: definition
kind: procedure
axis: algorithm
summary: "Take the leading eigenvectors of a sum of input outer products weighted by a bounded increasing function of the labels, and keep as many as stand apart from the bulk of the eigenvalues."
source: "[[defilippis2026optimal]]"
locator: "Definition 3.3 and Assumption 3.4"
models: ["[[Multi-index models]]"]
review: draft
---

Choose a function $T : \mathbb{R} \to \mathbb{R}$ that is bounded and strictly increasing and takes negative and positive values, for example $T(y) = y / (1 + |y|)$. Form the symmetric matrix

$$M = \sum_{i=1}^n T(y_i)\, x_i x_i^\top,$$

with eigenvalues $\mu_1 \ge \dots \ge \mu_d$. Let $r$ be the smallest index $i$ for which $\mu_{i+1} - \mu_{i+2} < C / \sqrt{d}$, with a constant $C$ chosen in advance. The estimate consists of the eigenvectors of $\mu_1, \dots, \mu_r$, each rescaled to squared norm $d$.

```quote
Given a pre-processing function ${\mathcal{T}}:\mathbb{R}\to\mathbb{R}$ on the labels, consider the symmetric random matrix $${\boldsymbol{T}}=\sum_{i=1}^{n}{\mathcal{T}}(y_{i}){\boldsymbol{x}}_{i}{\boldsymbol{x}}_{i}^{\top},$$ (13) with spectrum $\lambda_{1}\geq\lambda_{2}\geq\ldots\geq\lambda_{d}$. [...] we assume that ${\mathcal{T}}$ is bounded, strictly increasing and $\inf_{y}{\mathcal{T}}(y)<0<\sup_{y}{\mathcal{T}}(y)=:\tau$.
```

> [!notation]
> - $T$ — the function applied to the labels.
> - $M$ — the matrix whose eigenvectors are the estimate; the source writes it `T`.
> - $\mu_i$ — the $i$-th largest eigenvalue of $M$.
> - $r$ — the number of directions that are kept.
> - $C$ — the constant of the gap rule.

## Remarks

- The eigenvalues of $M$ form a continuous bulk and a few isolated values above it. In the bulk, neighbouring eigenvalues are close together, which is why a small gap marks its edge.
- The rule uses neither the link functions, nor the weights, nor the number of directions of the target.
- The source relates the method to training: with a slightly modified loss, $M$ is the Hessian of the loss of the first layer near zero weights, so the first gradient steps act on the weights like a power iteration with $M$ (Remark 3.5). This is a remark and not a theorem about gradient descent.
