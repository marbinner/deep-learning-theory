---
type: definition
kind: procedure
summary: The continuous piecewise-linear function through a finite set of points in one dimension, linear between consecutive inputs and linear on the two outer rays.
axis: algorithm
source: "[[savarese2019infinite]]"
locator: "Section 3, Theorem 3.3, Eq. (26)"
review: draft
---

A **linear spline interpolation** of a dataset $S = (x_i, y_i)_{i=1}^n$ with $x_1 < x_2 < \cdots < x_n$ is the continuous function $\tilde f$ that passes through every point, is linear between consecutive inputs,

$$\tilde f(x)=y_i+s_i\,(x-x_i)\quad\text{for } x_i\le x\le x_{i+1},$$

with slope $s_i=(y_{i+1}-y_i)/(x_{i+1}-x_i)$, and is linear on the two rays $x \le x_1$ and $x \ge x_n$. The two outer slopes are free; a particular interpolation fixes them, and the result about the representation cost of an interpolation takes the pair that minimizes the quantity it states.

> [!notation]
> - $\tilde f$ — the linear spline interpolation of the dataset.
> - $s_i$ — the slope of the spline on the piece indexed by $i$: between $x_i$ and $x_{i+1}$ for $1\le i\le n-1$, and on the left and right rays for $i=0$ and $i=n$.

```quote
For any dataset $S=(x_{n},y_{n})_{n=1}^{N},\,\,x_{n},y_{n}\in\mathbb{R}$,
where w.l.o.g. $x_{1}<x_{2}<\cdots<x_{N}$, (25) is minimized by the linear spline interpolation:

$$\tilde{f}(x)=\begin{cases}y_{1}+l_{0}(x-x_{1})&x\leq x_{1}\\
y_{n}+l_{n}(x-x_{n})&x_{n}\leq x\leq x_{n+1}\quad\text{ for some }n\in[N]\\
y_{N}+l_{N}(x-x_{N})&x\geq x_{N}\end{cases}$$

(26)

where $l_{n}=\frac{y_{n+1}-y_{n}}{x_{n+1}-x_{n}}$ for $n\in\{1,\cdots,N-1\}$, and $l_{0},l_{N}$ are chosen so as to minimize
```

## Remarks

- The source writes the number of points as `N` and the slope as `l_n`; this note writes $n$ and $s_i$, because $l$ is the index of a layer throughout this wiki.
- A linear spline is not smooth: its derivative jumps at every input, and the representation cost counts those jumps, as the result about the cost of an interpolation states. The outer slopes matter too, because the cost includes the change of slope from the first interval to the leftmost ray and from the last to the rightmost.
