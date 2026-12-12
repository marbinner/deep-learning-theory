---
type: assumption
summary: There is a constant c such that the square of the label has a finite exponential moment, E[exp(cY^2)] < infinity, so the label has tails no heavier than a Gaussian's.
axis: target
source: "[[yang2024rates]]"
locator: "Section 3, condition (11)"
review: draft
---

The label $Y$ of the regression model has a finite exponential moment of its square: there is a constant $c > 0$ such that

$$\mathbb{E}\left[\exp(cY^{2})\right] < \infty .$$

The label need not be bounded; the condition rules out tails heavier than a Gaussian's, and every bounded label meets it. The constant $c$ is fixed by the statement that uses the assumption.

> [!notation]
> - $Y$ — the label of the regression model, a real random variable paired with the input.
> - $c$ — the constant of the exponential-moment condition: the label's square has a finite moment-generating function at $c$.
> - $M$ — in the remarks, a bound on the label; not the weight bound of the network class.

```quote
In order to study the convergence rate of $\widehat{f}_{n}\to h$ as $n\to\infty$, we will assume that $h\in\mathcal{H}^{\alpha}(R)$ for some constant $R>0$ and make the following assumption on the distribution of $({\boldsymbol{X}},Y)$: there exists a constant $c>0$ such that

$$\mathbb{E}\left[\exp(cY^{2})\right]<\infty.$$
```

## Remarks

- The condition is on the distribution of the label and not on the target function: it says nothing about the smoothness of the regression function, which the results that use this assumption take from [[Target in a Holder ball on the unit cube]].
- It is weaker than a bound on the label: a label with $|Y| \le M$ almost surely has $\mathbb{E}[\exp(cY^2)] \le \exp(cM^2)$ for every $c$, so [[Labels with a finite exponential moment of their square]] holds for every bounded label and every $c$; the source's other results assume bounded labels instead. Here $M$ is a bound on the label, not the weight bound of the network class.
- The source states the condition in the regression section and uses it in the least squares rate of Theorem 8; the classification theorems state their own conditions on the label.