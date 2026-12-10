---
type: assumption
summary: The integral that defines the stochastic complexity of the model converges, so that the normalized maximum likelihood distribution exists.
axis: data
source: "[[grunwald2019minimum]]"
locator: "Section 2.1, Eq. (13)"
review: draft
---

The [[Stochastic complexity]] of the model is finite: the integral $\int_{\mathcal{Z}^n} \max_{\theta} q_\theta(z^n) \, v(\theta) \, \mathrm{d}z^n$ converges, so that the [[Universal distribution|normalized maximum likelihood distribution]] is defined and the smallest worst-case regret of a universal distribution for the model is attained. The condition is on the model, which is the family of distributions of the data.

```quote
It turns out that this maximin problem has a solution if and only if the complexity (4) is finite; and if it is fine, the unique solution is given by setting $\bar{p}=\bar{p}^{\text{\sc nml}}$, with $\bar{p}^{\text{\sc nml}}$ given by (3).
```

## Remarks

- The condition fails for most models on unbounded outcome spaces with a constant luckiness function, including the normal location family, because the integral diverges; the source's remedy is a nonuniform luckiness function, and Section 2.5 discusses how to choose one.
- The condition is on the data only in the sense that the model is a family of distributions of the data. It says nothing about the target, the architecture or the algorithm, and the results that hold under it are results about codes.
