---
type: assumption
summary: The activation cannot be written as a finite linear combination of shifted copies of itself, which holds for every continuous piecewise linear activation with at least two pieces.
axis: architecture
source: "[[nguyen2019connected]]"
locator: "Assumption 2.2 and Lemma 2.3"
review: draft
---

There are no non-zero coefficients $c_1, \dots, c_k$ and pairwise distinct shifts $a_1, \dots, a_k$ such that $\varphi(z) = \sum_{i=1}^{k} c_i \varphi(z - a_i)$ for every real $z$.

> [!notation]
> - $c_i$ — the coefficient of the $i$-th shifted copy of the activation.
> - $a_i$ — the $i$-th shift of the activation's argument.
> - $z$ — a real argument of the activation.

```quote
There do not exist non-zero coefficients $(\lambda_{i},a_{i})_{i=1}^{p}$ with $a_{i}\neq a_{j}\,\forall\,i\neq j$ such that $\sigma(x)=\sum_{i=1}^{p}\lambda_{i}\sigma(x-a_{i})$ for every $x\in\mathbb{R}.$ Assumption 2.2 is satisfied for every piecewise linear activation functions except the linear one as shown below.
```

## Remarks

- The source writes the activation as `σ`, the coefficients as `λ_i` and the number of terms as `p`; this wiki writes $\varphi$, $c_i$ and $k$, since $\lambda$ is a penalty and $p$ the number of parameters.
- The source's Lemma 2.3 shows that the condition holds for every continuous piecewise linear activation with at least two pieces, such as the [[ReLU]] and Leaky-ReLU, and for the exponential linear unit. A linear activation fails it.
