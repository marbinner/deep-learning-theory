---
type: definition
kind: property
summary: An estimate exactly recovers the signal when its distance to the signal, up to the sign the model cannot see, tends to zero relative to the norm of the signal.
axis: [target, algorithm]
source: "[[wang2021taf]]"
locator: "Section II, before Eq. (4); Theorem 1, Eq. (25)"
models: ["[[Phase retrieval]]"]
review: draft
---

An estimate $\hat\theta \in \mathbb{R}^d$ **exactly recovers** the signal $\theta^\star \in \mathbb{R}^d$ when its distance to the signal, taken up to the sign that [[Phase retrieval (definition)|phase retrieval]] cannot see, is small relative to the norm of the signal:

$$\frac{\min\bigl\{\lVert \hat\theta - \theta^\star \rVert,\ \lVert \hat\theta + \theta^\star \rVert\bigr\}}{\lVert \theta^\star \rVert} \quad\hbox{is small.}$$

Exact recovery is stronger than [[Weak recovery of a signal|weak recovery]]: an estimate that exactly recovers the signal has a correlation of order one with it, and the converse fails, since an estimate with a correlation bounded away from zero may be far from the signal. The source states the property for one signal in a fixed dimension, as the bound of its Eq. (25) holds at every iteration; a statement about the dimension then takes the numerator as a function of the dimension and the denominator rescales it.

```quote
To start, let us define the Euclidean distance of any estimate $\bm{z}$ to the solution set: ${\rm dist}(\bm{z},\,\bm{x}):=\min\,\{\left\|\bm{z}+\bm{x}\right\|,\,\left\|\bm{z}-\bm{x}\right\|\}$ for real signals [...] Furthermore, choosing a constant step size $\mu\leq\mu_{0}$ along with a truncation level $\gamma\geq 1/2$, and starting from any initial guess $\bm{z}_{0}$ satisfying (24), successive estimates of the TAF solver (tabulated in Algorithm 1) obey

$${\rm dist}\left(\bm{z}_{t},\bm{x}\right)\leq\rho\left(1-\nu\right)^{t}\left\|\bm{x}\right\|,\quad t=0,\,1,\,2,\,\ldots$$ (25)

for some $0<\nu<1$
```

## Remarks

- The source writes the estimate `z`, the signal `x` and the distance `dist(z, x)`, and takes the minimum over the two signs for a real signal and over the phases on the unit circle for a complex one. This note writes $\hat\theta$ and $\theta^\star$ and states the real case, the one the results of this page use.
- The source's estimate is an iterate $z_t$ of its algorithm and the bound of Eq. (25) holds at every $t$; the property above is what that bound says the iterates attain, and it is stated for an estimate without an algorithm, so that a result about a different estimator may claim it too.
- [[Weak recovery of a signal]] is a property of the correlation and is the weaker requirement the information-theoretic threshold of [[Phase retrieval below one half measurement per dimension is information-theoretically impossible]] speaks about; exact recovery is what [[Truncated amplitude flow recovers phase retrieval exactly at a sample size proportional to the dimension]] attains above a sample size proportional to the dimension.
- The property says nothing about the cost of finding the estimate: an estimate that exactly recovers the signal may be one no algorithm returns.
