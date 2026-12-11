---
type: result
summary: For every real-valued function of one variable, the least weight norm of an unbounded-width two-layer ReLU network that approximates it is a maximum of two derivative quantities.
rigor: proved
kind: theorem
provenance: published
source: "[[savarese2019infinite]]"
locator: "Theorem 3.1"
assumes: ["[[Two-layer ReLU network with a free hidden bias]]", "[[Unbounded width]]", "[[One-dimensional inputs]]"]
independent-of: [target, initialization, objective, algorithm]
quantity: "[[Representation cost (definition)]]"
models: ["[[Two-layer network]]"]
review: draft
---

Let the architecture be a [[Two-layer ReLU network with a free hidden bias]] with [[Unbounded width]], let the inputs be real numbers ([[One-dimensional inputs]]), and let the representation cost be the one of [[Representation cost (definition)]] with the squared norm of the non-bias weights as its parameter cost. For every function $f:\mathbb{R}\to\mathbb{R}$, with the integral taken as the total variation of $f'$ and the two limits existing when it is finite,

$$R_{\mathrm{rep}}(f)=\max\left(\int_{-\infty}^{\infty}\lvert f''(x)\rvert\,\mathrm{d}x,\ \bigl\lvert f'(-\infty)+f'(+\infty)\bigr\rvert\right),$$

where $f''$ is the weak second derivative, so that the integral is the total variation of $f'$ even where $f$ is not twice differentiable, and $f'(-\infty)$ and $f'(+\infty)$ are the limits of $f'$ at the two ends of the line, which exist when the integral is finite. The first term is the total variation of the derivative; the second is the absolute value of the sum of the two end slopes.

```quote
For any $f:\mathbb{R}\to\mathbb{R}$, we have:

$$\overline{R}(f)=\max\left(\,\int_{-\infty}^{\infty}\!\!\!\!\!\left\lvert{f^{\prime\prime}(x)}\right\rvert\mathop{}\!\mathrm{d}x\,,\,\left\lvert{f^{\prime}(-\infty)+f^{\prime}(\infty)}\right\rvert\,\right)\,\leq\int_{-\infty}^{\infty}\!\!\!\!\!\left\lvert{f^{\prime\prime}(x)}\right\rvert\mathop{}\!\mathrm{d}x+2\inf_{x}\left\lvert{f^{\prime}(x)}\right\rvert$$

where $f^{\prime\prime}$ is the weak (distributional) 2nd derivative and so the integral is well defined even if $f$ is not differentiable, and is equal to the total variation of $f^{\prime}$. We also denote $f^{\prime}(\infty)=\lim_{x\to\infty}f^{\prime}(x)$ and $f^{\prime}(-\infty)=\lim_{x\to-\infty}f^{\prime}(x)$, noting that if $\int_{-\infty}^{\infty}\!\!\left\lvert{f^{\prime\prime}(x)}\right\rvert\mathop{}\!\mathrm{d}x$ is finite, both limits must exist.
```

## Proof

In the source, Section 3. Writing the network as an integral of ReLUs against a signed measure over thresholds, the second derivative of the function is the density of that measure's total mass; the only freedom left is the mass that shifts between the forward- and backward-sloping units at each threshold, and it changes only the linear part of the function. The end slopes of $f$ fix the integral of that shift, and the smallest total mass of the measure is the solution of a one-dimensional convex program, whose value is the maximum in the statement. The proof works with distributions, not only differentiable functions, and the inequality in the statement follows from writing $f'(-\infty)+f'(+\infty)$ as twice $f'(x)$ plus the integral of $f''$ on either side of $x$.

## Remarks

- The source writes the representation cost as `\overline{R}(f)`; this note writes it $R_{\mathrm{rep}}(f)$, the symbol of [[Representation cost (definition)]].
- The theorem is about the extended cost, the limit over networks that approximate $f$: a finite network represents only a piecewise-linear function with a finite number of pieces, for which the exact cost is finite, and a general smooth function is only approached ([[savarese2019infinite]], Section 2).
- When the end-slope sum does not bind — when it is at most the total variation of the derivative — the cost is the total variation alone. The maximum is the general form, and the source's abstract states the maximum.
- The theorem says nothing about the training objective or the algorithm: it is a property of the architecture and the parameter cost, and holds whatever loss and optimizer are used.