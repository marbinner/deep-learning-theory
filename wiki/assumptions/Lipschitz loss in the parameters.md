---
type: assumption
aliases: [Lipschitz loss]
summary: The gradient of the loss with respect to the parameters is bounded in norm by the same constant for every example.
axis: objective
source: "[[hardt2016train]]"
locator: "Definition 3.2"
review: draft
---

For every example $(x,y)$ and every $\theta$ the gradient of the loss in the parameters is bounded:

$$\lVert \nabla_\theta \ell\bigl(f(x;\theta), y\bigr) \rVert \le G ,$$

with $G > 0$. The loss is then $G$-Lipschitz in the parameters: $|\ell(f(x;\theta),y) - \ell(f(x;\theta'),y)| \le G \lVert \theta - \theta' \rVert$ for all $\theta, \theta'$.

```quote
We say that $f$ is $L$-Lipschitz if for all points $u$ in the domain of
$f$ we have $\|\nabla f(x)\|\leq L.$ This implies that
$$|f(u)-f(v)|\leq L\|u-v\|\,.$$
```

> [!notation]
> - $G$ — the bound on the norm of the gradient of the loss with respect to the parameters.

## Remarks

- The source writes `L` for the bound and `f` for the loss; the wiki writes $G$, because $L$ is the depth of a network here, and writes the loss $\ell(f(x;\theta), y)$.
- The bound is on the gradient with respect to the parameters, not on the gradient with respect to the input, and it is uniform over the examples.
- It enters the stability bounds through the change of the loss when two sets of parameters differ: a bounded gradient turns a bound on the distance of the parameters into a bound on the loss.