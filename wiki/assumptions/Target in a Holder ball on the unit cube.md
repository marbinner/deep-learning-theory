---
type: assumption
title: "Target in a Hölder ball on the unit cube"
summary: The target lies in a Hölder ball of smoothness index and radius on the unit cube, so its derivatives up to an integer order are bounded and the derivatives of that order are Hölder continuous.
axis: target
source: "[[yang2024rates]]"
locator: "Section 2.1, the norm of C^{r,β} and the ball H^α(R)"
implies: ["[[Continuous target on a compact set]]"]
review: draft
---

The target $f^\star$ lies in the ball of radius $\rho$ of the Hölder space $C^{r,\beta}([0,1]^d)$ on the unit cube, written $\mathcal{H}^\alpha(\rho)$: the smoothness index is $\alpha = r + \beta$ with $r$ a non-negative integer and $0 < \beta \le 1$, and

$$\lVert f^\star \rVert_{C^{r,\beta}([0,1]^d)} \le \rho .$$

The norm takes the largest of the supremum norms of all partial derivatives of order at most $r$ and the Hölder seminorm of the derivatives of order exactly $r$: the function and its derivatives up to order $r$ are bounded, and the derivatives of order $r$ change by at most a fixed multiple of the $\beta$-th power of the distance. The integer $r$, the exponent $\beta$, the radius $\rho$ and the dimension $d$ are fixed by the statement that uses the assumption. For $\alpha = 1$ the class is the set of Lipschitz functions on the cube.

> [!notation]
> - $C^{r,\beta}$ — the Hölder space of functions whose partial derivatives up to integer order $r$ are bounded and whose derivatives of order $r$ are Hölder continuous with exponent $\beta$; the source writes the space as `C^{r,β}`.
> - $\alpha$ — the smoothness index of the target: $\alpha = r + \beta$ with $r$ a non-negative integer and $0 < \beta \le 1$.
> - $r$ — the integer order of the differentiable derivatives that the Hölder norm bounds, and the order up to which the partial derivatives are taken.
> - $\beta$ — the Hölder exponent of the derivatives of order $r$.
> - $\rho$ — the radius of the Hölder ball that the target lies in. The source writes it `R`.

```quote
We write $C^{r,\beta}([0,1]^{d})$ for the Banach space of all restrictions to $[0,1]^{d}$ of functions in $C^{r,\beta}(\mathbb{R}^{d})$. [...] For convenience, we will denote the ball of $C^{r,\beta}([0,1]^{d})$ with radius $R>0$ by $$\mathcal{H}^{\alpha}(R):=\left\{f\in C^{r,\beta}([0,1]^{d}):\|f\|_{C^{r,\beta}([0,1]^{d})}\leq R\right\}.$$ Note that, for $\alpha=1$, $\mathcal{H}^{1}(R)$ is a class of Lipschitz continuous functions.
```

## Remarks

- The condition is a condition on the smoothness of the target and on the domain alone: nothing is assumed of the distribution of the inputs or of how the target is sampled.
- The source writes the ball `H^α(R)`, the smoothness `\alpha` and the radius `R`; this wiki keeps $\alpha$ and $r$ and writes the radius $\rho$, because $R$ is the risk in this wiki's notation.
- A target in a Hölder ball is continuous on the compact cube, so [[Continuous target on a compact set]] holds for it too; the two are stated separately because this one adds smoothness, and because the results on convolutional networks that use it state it.
- The order of smoothness is the same kind of quantity as the order of the [[Sobolev space (definition)]], but the two classes are not comparable: the Hölder ball bounds derivatives up to an integer order and adds a Hölder condition on the last one, while the Sobolev space bounds weak derivatives in the essential-supremum sense up to an order. No implication between the two is recorded here.
- For $\alpha$ an integer the smoothness is of the Hölder type; for $\alpha$ a non-integer it is the fractional smoothness of a Lipschitz condition on the derivatives of order $\lfloor \alpha \rfloor$.