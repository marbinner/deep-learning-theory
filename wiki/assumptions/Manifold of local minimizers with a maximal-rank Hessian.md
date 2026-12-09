---
type: assumption
summary: The loss is four times differentiable and its minimizers form a manifold on which the Hessian has rank equal to the codimension.
axis: objective
source: "[[arora2022understanding]]"
locator: "Assumption 4.1"
about: ["[[Edge of stability]]"]
review: draft
---

Let $\mathcal{L}:\mathbb{R}^p\to\mathbb{R}$ be four times continuously differentiable. There is an integer $M$ with $1\le M\le p$ and a $(p-M)$-dimensional twice continuously differentiable submanifold $\Gamma$ of $\mathbb{R}^p$ such that every $\theta\in\Gamma$ is a local minimizer of $\mathcal{L}$ with $\mathcal{L}(\theta)=0$, and

$$\operatorname{rank}\bigl(H(\theta)\bigr)=M \qquad\text{for every } \theta\in\Gamma.$$

Let $U$ be the set of parameter vectors from which gradient flow converges to a point of $\Gamma$.

> [!notation]
> - $M$ — the rank of the Hessian on the manifold of minimizers, and the codimension of that manifold.
> - $\Gamma$ — the manifold of local minimizers of the loss.
> - $U$ — the set of parameter vectors from which gradient flow converges to $\Gamma$.

## Remarks

- The source writes the parameter vector as `x`; the wiki writes it $\theta$.
- The source notes that smooth activations such as tanh and GeLU satisfy the differentiability condition, and that overparameterization makes a manifold of minimizers plausible.
- The maximal-rank condition ensures that the projection onto $\Gamma$ is differentiable.
