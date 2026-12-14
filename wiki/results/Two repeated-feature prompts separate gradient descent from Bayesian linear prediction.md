---
type: result
summary: "Repeating an exact match moves the residual below its previous square for a fixed gradient schedule and above it for Gaussian linear prediction. Nearest-neighbor copying gives zero residual on both prompts."
rigor: proved
kind: proposition
assumes: ["[[Two orthogonal inputs with repeated labels in a prompt]]", "[[Prediction rules for the repeated-feature prompts]]", "[[Squared loss]]", "[[Linear predictor]]"]
models: ["[[Linear regression]]"]
independent-of: [regime]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[In-context learning]]", "[[Distinguishing inference algorithms in context]]"]
review: draft
---

A single prompt can give the same answer under one gradient step and a Gaussian posterior mean. Replace **one** example and the two rules separate even if the gradient schedule is unknown.

Compare two linear predictors with a nearest-neighbor baseline. Use [[Two orthogonal inputs with repeated labels in a prompt|two prompts]] of length three. The first has one copy of $((1,0),1)$ and two copies of $((0,1),0)$. The second reverses the counts. Query $(1,0)$ in both. For each of the [[Prediction rules for the repeated-feature prompts|three prediction rules]], let $r_j$ be one minus the prediction when there are $j$ exact matches.

- For gradient descent, $0<r_1<1$ and $0\leq r_2<r_1^2$.
- For Gaussian linear prediction, $0<r_1<1$ and $r_2=r_1/(2-r_1)>r_1^2$.
- For nearest-neighbor copying, $r_1=r_2=0$.

For example, one step of size $1/2$ and noise variance one both give $r_1=1/2$. On the second prompt the one-step residual is zero, every allowed gradient schedule with that first residual gives less than $1/4$, and the Bayesian residual is $1/3$.

> [!notation]
> - $r_j$ — residual at the query with $j$ exact matches.

```figure
id: repeated-query-residuals
title: What does a second copy change?
about: At each interior first residual the Bayesian curve lies above the square. Every allowed gradient schedule lies strictly below the square. The third curve shows equal steps chosen to match the first residual. Copying the nearest label gives the origin.
x: residual with one copy | 0 .. 1
y: residual with two copies | 0 .. 1.03
control: steps | gradient steps | 1, 2, 4, 8, 16 | 2
series: Gaussian prediction | x/(2-x)
series: square | x^2
series: equal steps | if(x>=0.5^steps,(2*x^(1/steps)-1)^steps,nan)
```

## Proof

For the gradient rule the first weight starts at zero. With $j$ copies of the queried input, a step of size $\eta_t$ increases this weight by $j\eta_t$ times its current residual. The other input is orthogonal to the query. Hence

$$r_1=\prod_t(1-\eta_t),\qquad r_2=\prod_t(1-2\eta_t).$$

Every factor of the second product is nonnegative and at most the square of the corresponding first factor, since $(1-\eta_t)^2-(1-2\eta_t)=\eta_t^2$. At least one comparison is strict, and the first product is positive.

For the Bayesian rule the posterior density of the first weight $w_1$ is proportional to

$$\exp\left(-\frac{w_1^2}{2}-\frac{j(1-w_1)^2}{2\sigma^2}\right).$$

Completing the square gives mean $j/(j+\sigma^2)$. The independent query noise has mean zero, so $r_j=\sigma^2/(j+\sigma^2)$. Eliminating the variance gives $r_2=r_1/(2-r_1)$ and

$$r_2-r_1^2=\frac{r_1(1-r_1)^2}{2-r_1}>0.$$

Finally every nearest example is an exact match with label one, proving the last case.

## Remarks

If each measured residual is within $\varepsilon$ of its true value, clip it to $[0,1]$. The error in the difference $r_2-r_1^2$ is then at most $3\varepsilon$, since squaring on that interval changes differences by at most a factor of two. A measured gap larger in magnitude certifies its sign. There is no uniform positive gap near the endpoints.

> [!notation]
> - $\varepsilon$ — absolute error bound on either measured residual.

The test distinguishes these input-output rules. An observed sign alone cannot identify what a transformer computes internally. Adaptive steps, correlated observation noise or treating duplicates as one observation change the comparison.
