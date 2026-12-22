---
type: assumption
summary: The target is a sum of a constant, a linear function of the input along a unit vector and higher powers of such projections, each of order one at every input dimension.
axis: target
source: "[[narovlansky2026early]]"
locator: "Section 6, Eq. (6.6)"
review: draft
---

The labels are the values of a target function

$$f^\star(x)=y_0+v_1^\top x+(v_2^\top x)^2+\cdots,$$

a constant plus powers of projections of the input on unit vectors $v_1,v_2,\dots$ in $\mathbb{R}^d$. For standard Gaussian inputs every part is of order one at every input dimension. There is no label noise.

> [!notation]
> - $y_0$ — the constant part of the target.
> - $v_1$, $v_2$ — the unit vectors along which the linear and the quadratic part vary.

```quote
where $v_{1}^{2}=v_{2}^{2}=1$ so that $y$ is order 1. Note that the quadratic term could depend more generally on a matrix of coefficients instead of the rank 1 case of the vector $v_{2}$, but that will not change our conclusions.
```

## Remarks

- The higher part may have a more general form: the source says that a quadratic form in place of $(v_2^\top x)^2$ does not change its conclusions.
