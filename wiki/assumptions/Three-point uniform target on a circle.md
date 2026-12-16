---
type: assumption
summary: "The target distribution is uniform on three points at equally spaced angles on a circle."
axis: data
source: "[[arora2017generalization]]"
locator: "Appendix C, before Definition 4"
review: draft
---

The **three-point uniform target** is the distribution that places probability $1/3$ on each of three points at angles $0$, $2\pi/3$ and $4\pi/3$ on a circle.

```quote
We consider a simple example where we try to generate points on a circle. The true distribution $\mathcal{D}_{true}$ has $1/3$ probability to generate a point at angle $0,2\pi/3,4\pi/3$.
```

## Remarks

- The source calls this the true distribution and uses it in its Examples 1 and 2 (Appendix C). The angles place the three modes equally far apart on the circle.
- The generator of the example has the capacity to reproduce the target exactly: taking its three parameters equal to the three true angles does so. A failure to converge there is not due to lack of expressiveness.
