---
type: assumption
summary: "A network whose gradient approaches, at large parameters, a degree-$(M-1)$ homogeneous limit, with the difference bounded by a function that grows more slowly than the $(M-1)$-th power of the parameter norm."
axis: architecture
source: "[[cai2025implicit]]"
locator: "Assumption 3"
review: draft
---

Let $f$ be a near-$M$-homogeneous network as in [[Near-homogeneous network]]. The [[Weak-homogeneous gradient]] condition holds when $f$ is continuously differentiable in its parameters on the training inputs and the limit of the gradient, divided by the $(M-1)$-th power of a scaling that grows to infinity, exists for every parameter value and training input; call this limit the homogeneous gradient and write it $(\nabla f)_{\mathsf{H}}$. The difference between the gradient and this limit is bounded by a function $\mathsf{r}$ that grows more slowly than $\lVert \theta \rVert^{M-1}$: $\lVert \nabla f(\theta; x) - (\nabla f)_{\mathsf{H}}(\theta; x) \rVert \le \mathsf{r}(\lVert \theta \rVert)$ with $\mathsf{r}(x)/x^{M-1} \to 0$ as $x \to \infty$. The source notes that for $M \ge 2$ this holds whenever the gradient is component-wise near-$(M-1)$-homogeneous, and that the condition is less restrictive than that and allows $M = 1$.

> [!notation]
> - $\mathsf{r}$ — the function that bounds the difference between the gradient and its homogeneous limit, growing more slowly than $\lVert \theta \rVert^{M-1}$.
> - $\mathsf{H}$ — the label of the homogeneous limit, in $(\nabla f)_{\mathsf{H}}$.

```quote
Assumption 3 (Weak-homogeneous gradient). Assume that the network $f(\bm{\theta};\mathbf{x})$ is continuously differentiable with respect to $\bm{\theta}$ for $\mathbf{x}\in(\mathbf{x}_{i})_{i=1}^{n}$ and that $\lim_{r\to\infty}{\nabla f(r\bm{\theta};\mathbf{x})}/{r^{M-1}}$ exists for all $\bm{\theta}$ and $\mathbf{x}\in(\mathbf{x}_{i})_{i=1}^{n}$. [...] where $\mathsf{r}:\mathbb{R}_{\geq 0}\to\mathbb{R}_{\geq 0}$ is a function such that $\lim_{x\to+\infty}\frac{\mathsf{r}(x)}{x^{M-1}}=0.$
```

## Remarks

- The condition restricts the architecture only: it is a regularity assumption on the network's gradient, needed to compare the gradient of $f$ with that of its homogenization, not a property of the data or of the algorithm.
- The source states that this comparison is what the KKT convergence of Theorem 3.5 needs: "To ensure the limiting direction satisfies the KKT conditions of Equation P, we need to compare the gradients of $f$ and $f_{\mathsf{H}}$. This comparison requires an additional regularity assumption."