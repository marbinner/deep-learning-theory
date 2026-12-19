---
type: result
summary: In scalar ridge regression the exact effect of deleting a group is its linear estimate divided by one minus its share of the curvature. This can reverse the ranking of two groups of the same size.
rigor: proved
kind: proposition
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Influence functions and data attribution]]", "[[Influence of a group of examples]]"]
assumes: ["[[One-dimensional inputs]]", "[[Real-valued labels]]", "[[Linear regression (definition)]]", "[[Convex loss with a strongly convex ridge penalty]]"]
independent-of: [initialization, algorithm, regime]
quantity: ["[[Influence of a training example on the parameters]]"]
models: ["[[Linear regression]]"]
review: draft
---

Which of two groups changes a prediction more when removed? Even with the exact Hessian and a unique minimizer, a first-order estimate can give the opposite answer to retraining.

Fit the [[Linear predictor|linear predictor]] $x\mapsto wx$ to the four pairs $(x_i,y_i)$ in two groups,

$$G_1=\{(1,2),(1,3)\},\qquad G_2=\{(2,1),(2,2)\}.$$

Minimize $\frac12\sum_i(wx_i-y_i)^2+\frac12w^2$. Measure the absolute change in the prediction at $x=1$. Keep the penalty fixed and use a sum of losses throughout. The estimate adds the individual [[Influence of a training example on the parameters|influences]] for removal before taking the absolute value.

| Group removed | First-order estimate | Exact change |
| --- | --- | --- |
| $G_1$ | $3/11$ | $1/3$ |
| $G_2$ | $2/11$ | $2/3$ |

More generally, for any finite sample and penalty $\lambda w^2/2$ with $\lambda>0$, downweight each example in a group $J$ from one to $1-u$, where $0\leq u\leq 1$. Write $w_J(u)$ for the minimizer. The exact change is

$$w_J(u)-w_J(0)=\frac{u\,w_J'(0)}{1-u h_J},\qquad
h_J=\frac{\sum_{i\in J}x_i^2}{\lambda+\sum_i x_i^2}.$$

Thus groups with equal shares of the curvature preserve their ranking by absolute effect. Equal numbers of examples do not ensure equal shares.

> [!notation]
> - $G$ — a group of input and label pairs, indexed by 1 or 2 in the example.
> - $J$ — a subset of training indices.
> - $u$ — the fraction of each group member's weight removed.
> - $h_J$ — the fraction of the original objective's second derivative contributed by the group.

```figure
id: ridge-group-reversal
title: Which group matters more as its weight decreases?
about: The colored curves show the absolute change at input one after refitting. The grey lines give the linear estimates. The initial slope is larger for group 1. At a removed fraction of 0.55 the curves cross, and removing all of group 2 has twice the effect of removing all of group 1.
x: fraction of group weight removed | 0 .. 1
y: absolute prediction change | 0 .. 0.7
series: refit for group 1 | 3*x/(11-2*x)
series: refit for group 2 | 2*x/(11-8*x)
series: first order for group 1 | 3*x/11 | grey
series: first order for group 2 | 2*x/11 | grey
rule: x = 0.55 | equal effects
```

## Proof

Write $H=\lambda+\sum_i x_i^2$ and $\hat w=w_J(0)$. The derivative of the full objective vanishes at $\hat w$. The derivative of the downweighted objective there is $-u\sum_{i\in J}x_i(x_i\hat w-y_i)$, and its second derivative everywhere is $H(1-u h_J)\geq\lambda$. Solving the linear equation for its unique zero gives

$$w_J(u)-\hat w=\frac{u\sum_{i\in J} x_i(x_i\hat w-y_i)}{H(1-u h_J)}.$$

Differentiating at zero removes the denominator's correction factor. The resulting sum is exactly the sum of the derivatives for downweighting the examples individually. Substitution gives the claimed identity.

For the four points, $H=11$ and $\hat w=11/11=1$. The two numerator sums are $-3$ and $2$. The groups contribute $2$ and $8$ to the second derivative. The absolute changes are therefore $3u/(11-2u)$ and $2u/(11-8u)$. They agree for positive $u$ precisely at $u=11/20$. Their slopes at zero and values at one give the table.

## Remarks

- On [[Influence of a group of examples]]: In one-dimensional linear regression with a ridge penalty and the exact minimizer, this result computes the exact effect of removing a group as the first-order additive estimate divided by $1-u h_J$, with $h_J$ the group's share of the curvature: it answers the open problem in this special case and names the group-curvature share as the quantity accounting for the gap between the additive estimate and the true effect, including a full ranking reversal between two equal-sized groups at complete removal.

The ranking is by magnitude. Removing the groups moves the prediction in opposite directions. The example uses a fixed test input and compares a derivative with a finite deletion. It says nothing about how often a reversal occurs on a random sample.
