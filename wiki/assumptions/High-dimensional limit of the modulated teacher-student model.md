---
type: assumption
summary: The input dimension and number of samples go to infinity together while the sample-to-dimension ratio stays finite.
axis: regime
source: "[[pezeshki2022multiscale]]"
locator: "Section 2.1, Eq. (5)"
review: draft
---

The dimension $d$ and number of training samples $n$ tend to infinity together with their ratio $n/d$ converging to a finite positive constant of order one.

```quote
As shown in Bös et al. (1993), if $n,d\rightarrow\infty$ with a constant ratio $\frac{n}{d}<\infty$, Eq. 5 can be written as a function of two macroscopic scalar variables $R,Q\in\mathbb{R}$,
```

## Remarks

- This is the limit in which the source's two scalar order parameters describe the generalization error; the training step count $t$ and the modulation condition number are held fixed.
- It says which sizes grow, not what the training rule or the data law is.
