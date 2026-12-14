---
type: result
summary: For a ridge fit, removing one example can increase the squared test loss even when its first-order estimate is negative. The full fit determines exactly when this happens.
kind: proposition
rigor: proved
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Sign of an influence estimate]]", "[[Influence functions and data attribution]]"]
assumes: ["[[Linear regression (definition)]]", "[[Real-valued labels]]", "[[Exact minimizer of the training objective]]"]
independent-of: [data, initialization, regime]
models: ["[[Linear regression]]"]
quantity: ["[[Influence function estimate of leave-one-out influence]]"]
review: draft
---

Take [[Linear regression (definition)|ridge regression]] with objective $\frac12\sum_j(x_j^\top w-y_j)^2+\frac{\lambda}{2}\lVert w\rVert^2$, with $\lambda>0$. Keep the penalty fixed on deleting example $i$. The objective uses a sum of losses. Dividing the entire objective, including its penalty, by $n$ gives the same fit and the same deletion path. Use half the squared error on one test pair $(x_{\mathrm{te}},y_{\mathrm{te}})$.

At the full fit $\hat w$, let $H=\sum_j x_jx_j^\top+\lambda I$. Compute

$$r=x_{\mathrm{te}}^\top\hat w-y_{\mathrm{te}},\quad
h_i=x_i^\top H^{-1}x_i,\quad
v_i=(x_{\mathrm{te}}^\top H^{-1}x_i)(x_i^\top\hat w-y_i).$$

The [[Influence function estimate of leave-one-out influence|first-order loss estimate]] is $r v_i$. The exact change in test loss after deletion is

$$\Delta_i=\frac{r v_i}{1-h_i}+
\frac{v_i^2}{2(1-h_i)^2}.$$

In particular, a positive estimate certifies an increase. A **negative** estimate gives an increase precisely when

$$|v_i|>2(1-h_i)|r|.$$

The prediction then crosses the test label and ends farther from it than it started. Equality gives zero change. When the estimate is zero because the original test residual vanishes, any nonzero prediction change increases the loss.

> [!notation]
> - $r$ — original test residual.
> - $h_i$ — ridge leverage of the example being removed.
> - $v_i$ — derivative of the prediction as the example loses weight.
> - $\Delta_i$ — loss after removal minus loss before removal.
> - $x_{\mathrm{te}}$ — test input.
> - $y_{\mathrm{te}}$ — test label.

## Proof

Reduce the weight of example $i$ from one to $1-u$ for $0\leq u\leq 1$. Write $w(u)$ for the optimum. Subtract the full normal equations from those for the new fit to get

$$(H-u x_ix_i^\top)(w(u)-\hat w)=u x_i(x_i^\top\hat w-y_i).$$

Even at $u=1$ the matrix is positive definite because the penalty remains. For $x_i\ne 0$, evaluating its quadratic form at $H^{-1}x_i$ gives $h_i(1-h_i)>0$. For $x_i=0$, $h_i=0$. Thus $1-u h_i>0$ throughout.

The matrix on the left sends $H^{-1}x_i$ to $(1-u h_i)x_i$. Solving along this direction and taking the inner product with the test input gives a prediction change of $u v_i/(1-u h_i)$. Add this to $r$, square, subtract $r^2$ and divide by two. Differentiating at zero gives the first-order estimate. Evaluating at one gives the stated loss change and factoring it yields the sign test.

> [!notation]
> - $u$ — fraction of one example's weight removed.

## Remarks

For a scalar input, take the training pairs $(1,4)$ and $(1,0)$, the test pair $(1,1)$ and $\lambda=1$. Remove the first training pair. The fit changes from $4/3$ to zero. The linear estimate is $-8/27$, yet the loss goes from $1/18$ to $1/2$, an increase of $4/9$.

```figure
id: ridge-single-deletion-loss
title: The test loss first falls and then rises
about: In the two-example fit, the slope fitted after removing a fraction u of the first weight is 4(1−u)/(3−u). The test loss returns to its original value at u equal to 0.6. Complete removal increases it, even though its initial derivative is negative.
x: fraction of weight removed | 0 .. 1
y: change in test loss | -0.32 .. 0.47
series: exact change | 0.5*(4*(1-x)/(3-x)-1)^2-1/18
series: first order | -8*x/27
rule: y = 0 | unchanged
rule: x = 0.6 | equal losses
```

This calculation uses the exact ridge minimizer at every weight. It does not track an optimizer stopped after a fixed number of updates.
