---
type: result
summary: "Without the population reference, even observing every training example can leave a nonvanishing chance of predicting the wrong first update at a small risk level."
kind: theorem
rigor: proved
assumes: ["[[Two nearby input laws for a scalar quadratic predictor]]", "[[A scalar quadratic predictor at zero]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Fixed parameter dimension as the sample grows]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
models: ["[[Quadratic models of training]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]", "[[Quadratic models of training]]"]
review: draft
---

Use [[Two nearby input laws for a scalar quadratic predictor]] and [[A scalar quadratic predictor at zero]]. Train by full-batch [[Gradient descent (definition)|gradient descent]] with $\eta=1/2$ on half the mean [[Squared loss|squared loss]]. Under either law the start is within $O(n^{-1/2})$ of a stationary point of strictly negative curvature.

Give a forecaster the full sample, the predictor, the training rule and both possible laws. Withhold which law holds and its stationary point. For any such forecast $\hat\tau$ of the [[Time to a specified drop in population risk|first passage time]], even allowing independent randomization,

$$\liminf_{n\to\infty}\max_{\sigma=\pm1}
\mathbb P_\sigma\{\hat\tau\ne\tau(1/(2n))\}>0.$$

> [!notation]
> - $\hat\tau$ — forecast of the first passage time, possibly infinite.

## Proof

Put $u=\sigma/\sqrt n$, the population mean of $x$. Expanding the population risk gives

$$R(0)-R(\theta)=2u\theta+\tfrac12\theta^2-\tfrac12u\theta^3-\tfrac18\theta^4.$$

For $u$ near zero, $R'$ has a root near zero by the implicit function theorem since $R''(0)=-1$. This root is $-2u+O(u^3)$ by substitution, with second derivative tending to $-1$.

Let $\bar x$ be the training mean and $Z=\sqrt n\,\bar x$. The first update gives $\theta_1=\bar x$ exactly. Thus

$$n\Delta_1=2\sigma Z+\tfrac12 Z^2-\frac{\sigma Z^3}{2n}-\frac{Z^4}{8n}.$$

On $E=\{3/4\le Z\le5/4\}$ this exceeds $1/2$ for $\sigma=1$ and is less than $1/2$ for $\sigma=-1$, for all sufficiently large $n$. Hence the correct first time is one for the first law and different from one for the second on the very same samples.

Let $\mathbb P_0$ denote the product law of fair signs. For each ordered sample the ratio of its probability under $\mathbb P_\sigma$ to that under $\mathbb P_0$ is

$$(1-1/n)^{n/2}
\left(\frac{1+1/\sqrt n}{1-1/\sqrt n}\right)^{\sigma Z\sqrt n/2}.$$

Its logarithm is $-1/2+\sigma Z+o(1)$ uniformly on $E$. In particular both ratios exceed $\mathrm e^{-2}$ there for all sufficiently large $n$. For any fixed sample in $E$, the two conditional error probabilities sum to at least one, since the same output cannot be correct under both laws. Averaging over the fair law shows the larger error is at least $\mathrm e^{-2}\mathbb P_0(E)/2$. This has positive limit by the central limit theorem for fair signs. ∎

> [!notation]
> - $u$, $\bar x$, $Z$ — input mean, sample mean and sample mean times the square root of sample size.
> - $E$, $\mathbb P_0$ — event on which the answers differ and law of independent fair signs.

## Remarks

This is a uniform obstruction using laws that change with $n$. It is compatible with [[Predicting a population risk drop from the training gradient and Hessian]], which fixes a population law and uses the reference offset at this risk scale. A forecast seeing the exact stationary point could distinguish these two laws.
