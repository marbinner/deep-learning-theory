---
type: definition
kind: quantity
summary: The empirical distribution of the per-example logit margin within one class, whose cumulative distribution gives the fraction of that class's instances in the evaluated sample with margin at most a threshold.
source: "[[jitkrittum2022elm]]"
locator: "Appendix B.1"
review: draft
---

For a scorer $f$ with logit vector $f(x)\in\mathbb{R}^{c}$ on $c$ classes with label space $\mathcal{Y}=[c]$, the class-conditional margin of an example $(x,y)$ is

$$\varrho(x,y)=f_y(x)-\max_{y'\ne y} f_{y'}(x).$$

For a class $k$, the **classwise margin distribution** is the empirical distribution of $\varrho(x,y)$ over the instances of class $k$ (those with $y_i=k$) in the sample being evaluated. Its cumulative distribution at a threshold $\tau$ is

$$\hat F_k(\tau)=\frac{1}{n_k}\sum_{i:\,y_i=k}\mathbf{1}\{\varrho(x_i,y_i)\le\tau\},$$

where $n_k$ is the number of instances of class $k$ in the sample. A statistic of the classwise margin distribution is any summary of this distribution, such as its minimum, mean, variance or a quantile.

```quote
For a given label $y$, we plot the cumulative distribution of the margins $\gamma(x,y)\stackrel{{\scriptstyle.}}{{=}}f_{y}(x)-\max_{y^{\prime}\neq y}f_{y^{\prime}}(x)$ for instances $x$ with label $y$.
```

> [!notation]
> - $c$ — the number of classes.
> - $\varrho(x,y)$ — the margin of example $(x,y)$: the gap between the score of the true label and the largest other score. The source writes it `$\gamma(x,y)$`.
> - $\tau$ — a margin threshold.
> - $\hat F_k$ — the empirical cumulative distribution of margins in class $k$.

## Remarks

The source writes the cumulative distribution for each label without naming it; this note names it and writes the empirical cumulative distribution explicitly. The margin is measured in the scorer's logit units, so it is not invariant to rescaling all scores, and the source's cumulative distributions are plotted for several methods (one trained model per method) on CIFAR100-LT.
