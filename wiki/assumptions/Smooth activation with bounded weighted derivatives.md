---
type: assumption
summary: The activation is four times continuously differentiable, its first derivative is bounded and its higher derivatives decay like one over the argument, and it is strictly increasing or has uniformly positively correlated derivatives.
axis: architecture
source: "[[young2026when]]"
locator: "Assumption 2"
models: ["[[Single-index models]]"]
review: draft
---

The activation $\varphi$ is four times continuously differentiable, its first derivative is bounded by a constant, and its derivatives of orders two, three and four decay so that $(1 + |t|)\,|\varphi^{(k)}(t)|$ is bounded by the same constant for $k = 2, 3, 4$; and either $\varphi' > 0$ pointwise, or the more general condition that $\mathbb{E}[\varphi'(u)\varphi'(v)]$ is bounded below by a positive constant over the pairs of projections $(u, v)$ to which the result is applied. The decay holds for GELU, SiLU, softplus, tanh and the logistic function, whose higher derivatives are polynomials times exponentially decaying factors; ReLU fails it. Softplus and tanh satisfy the monotonicity pointwise; GELU and SiLU are not strictly monotone and enter through the weaker condition.

```quote
$\sigma\in C^{4}(\mathbb{R})$ satisfies (i) $\|\sigma^{\prime}\|_{\infty}\leq L$, (ii) $(1+|t|)|\sigma^{(k)}(t)|\leq L$ for $k=2,3,4$, and (iii) $\sigma^{\prime}>0$ pointwise, or more generally $m_{\sigma}:=\inf\mathbb{E}[\sigma^{\prime}(u)\sigma^{\prime}(v)]>0$ over the pairs of projections $(u,v)$ to which the theorem is applied.
```

> [!notation]
> - $u$ — the projection of the input on the parameter, the first argument of the expectation.
> - $v$ — the projection of the input on the target direction, $v = v_\star^\top x$.

## Remarks

- The monotonicity is what the learning signal needs: [[Spherical online SGD stays incoherent under product input laws]] and the rate results use it to keep the signal of a delocalized pair negative along the trajectory, and the source proves that a pointwise positive $\varphi'$ makes $\mathbb{E}[\varphi'(u)\varphi'(v)]$ uniformly bounded below on every pair of mean-zero, unit-variance projections (its Lemma 1).
- The condition is on the activation of the target, which is also the function the trained neuron computes: in these results the student and the teacher share the link.
- The source's symbol for the activation is `\sigma`; this wiki writes $\varphi$.