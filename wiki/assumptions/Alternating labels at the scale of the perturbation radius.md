---
type: assumption
summary: On the unit interval, the label is deterministic and alternates between the two classes on intervals of width equal to the perturbation radius.
axis: [data, target]
source: "[[zhang2019theoretically]]"
locator: "Section 2.4, Eq. (2)"
review: draft
---

Let $x$ be uniform on $[0,1]$, let the perturbation radius be $\varepsilon>0$, and for $k=0,1,\dots,\left\lceil\frac{1}{2\varepsilon}-1\right\rceil$ let the label $y\in\{-1,+1\}$ be determined by $x$:

$$y=-1 \quad\text{if } x\in[2k\varepsilon,(2k+1)\varepsilon),\qquad y=+1 \quad\text{if } x\in((2k+1)\varepsilon,(2k+2)\varepsilon].$$

> [!notation]
> - $\varepsilon$ — the perturbation radius, which is also the width of each label interval in the construction.

```quote
Example.
Consider the case $(X,Y)\sim\mathcal{D}$, where the marginal distribution over the instance space is a uniform distribution over $[0,1]$, and for $k=0,1,...,\lceil\frac{1}{2\epsilon}-1\rceil$,

$$\begin{split}\eta(x)&:=\Pr(Y=1|X=x)\\
&=\begin{cases}0,&x\in[2k\epsilon,(2k+1)\epsilon),\\
1,&x\in((2k+1)\epsilon,(2k+2)\epsilon].\end{cases}\end{split}$$
```

## Remarks

- The source writes the conditional probability that the label is $+1$ as `eta(x)` and lets it take the values $0$ and $1$; since its labels lie in $\{\pm 1\}$, this means the label is deterministic and equal to the sign of `2 eta(x) - 1`. The source's `X` and `Y` are written $x$ and $y$ here.
- Adjacent intervals of opposite labels are of width $\varepsilon$; every input is within distance $\varepsilon$ of an input of the other class, which is what creates the boundary error in [[A label pattern at the perturbation scale has standard error zero and robust error one]].
