---
type: result
summary: Among the functions that interpolate a finite set of points in one dimension, a linear spline interpolation whose two outer slopes minimize the stated quantity has the least representation cost of an unbounded-width two-layer ReLU network.
rigor: proved
kind: theorem
provenance: published
source: "[[savarese2019infinite]]"
locator: "Theorem 3.3"
assumes: ["[[Two-layer ReLU network with a free hidden bias]]", "[[Unbounded width]]", "[[One-dimensional inputs]]"]
uses: ["[[Linear spline interpolation]]"]
independent-of: [target, initialization, objective, algorithm]
quantity: "[[Representation cost (definition)]]"
models: ["[[Two-layer network]]"]
review: draft
---

Let $S=(x_i,y_i)_{i=1}^{n}$ be a dataset with $x_1<x_2<\cdots<x_n$, let the inputs be real numbers ([[One-dimensional inputs]]), and let the architecture be a [[Two-layer ReLU network with a free hidden bias]] with [[Unbounded width]]. Among all functions $f:\mathbb{R}\to\mathbb{R}$ that satisfy $f(x_i)=y_i$ for every $i$, a function of least representation cost is a [[Linear spline interpolation]] whose outer slopes $s_0$ and $s_n$ minimize

$$\max\left(\sum_{i=0}^{n-1}\lvert s_{i+1}-s_i\rvert,\ \lvert s_0+s_n\rvert\right),$$

where $s_i$ is the slope between $x_i$ and $x_{i+1}$ for $1\le i\le n-1$, $s_0$ is the slope of the leftmost ray and $s_n$ that of the rightmost ray.

```quote
For any dataset $S=(x_{n},y_{n})_{n=1}^{N},\,\,x_{n},y_{n}\in\mathbb{R}$,
where w.l.o.g. $x_{1}<x_{2}<\cdots<x_{N}$, (25) is minimized by the linear spline interpolation:

$$\tilde{f}(x)=\begin{cases}y_{1}+l_{0}(x-x_{1})&x\leq x_{1}\\
y_{n}+l_{n}(x-x_{n})&x_{n}\leq x\leq x_{n+1}\quad\text{ for some }n\in[N]\\
y_{N}+l_{N}(x-x_{N})&x\geq x_{N}\end{cases}$$

(26)

where $l_{n}=\frac{y_{n+1}-y_{n}}{x_{n+1}-x_{n}}$ for $n\in\{1,\cdots,N-1\}$, and $l_{0},l_{N}$ are chosen so as to minimize

$$\begin{split}\max\left(\sum_{n=0}^{N-1}\left\lvert{l_{n+1}-l_{n}}\right\rvert,\left\lvert{l_{0}+l_{N}}\right\rvert\right)\end{split}$$
```

## Proof

In the source, Section 3. The representation cost of a piecewise-linear function is the total variation of its derivative, which is the sum of the changes of slope at its breakpoints, together with the end-slope term of [[The representation cost of a univariate two-layer ReLU network is the maximum of the variation and the end-slope sum]]. Every interpolating function is first perturbed to a smooth function. At the midpoint between two consecutive inputs, the slope of the smooth function is within a small error of the slope of the spline on that interval; the total variation of the smooth function is therefore at least the sum of the changes of slope of the spline, and its end-slope term is at least the spline's optimal one, both up to that error. The error vanishes as the perturbation is removed, so no interpolant has a smaller cost.

## Remarks

- The source writes the number of points as `N` and the slopes as `l_n`; this note writes $n$ and $s_i$, because $n$ is the number of samples and $l$ is the index of a layer throughout this wiki.
- The minimizer is not unique: the source's Figure 1 shows two networks that fit the same points at the same optimal cost with different functions, because changing a slope gradually instead of abruptly does not change its total variation ([[savarese2019infinite]], Section 3).
- The result is about interpolation with no loss: the source states it as the problem of minimizing the representation cost subject to the interpolation constraints (Eq. (25)), and it is not a statement about a training run.