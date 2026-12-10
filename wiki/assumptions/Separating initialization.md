---
type: assumption
summary: The support of the initial distribution separates two sets of the parameter space, so that every continuous path from one to the other meets it.
axis: initialization
source: "[[chizat2018global]]"
locator: "Theorem 3.3 and Theorem 3.5"
review: draft
---

The support of the initial distribution $\rho_0$ of a [[Wasserstein gradient flow]] separates two sets of the parameter space: every continuous path that starts in one of them and ends in the other meets the support. Which two sets depends on the structure of the model. In the 2-homogeneous case they are two concentric spheres around the origin, and the support lies inside the outer one. In the partially 1-homogeneous case they are the two slices of the parameter space at the two ends of an interval of output weights, and the support lies between them.

```quote
let $(\mu_{t})_{t\geq 0}$ be a Wasserstein gradient flow of $F$ such that, for some $0<r_{a}<r_{b}$, the support of $\mu_{0}$ is contained in $B(0,r_{b})$ and separates the spheres $r_{a}{\mathbb{S}}^{d-1}$ and $r_{b}{\mathbb{S}}^{d-1}$.
```

## Remarks

- The condition can only be met in the many-particle limit: a finite number of particles cannot separate two spheres, or the two ends of an interval, in a space of dimension at least two ([[chizat2018global]], Section 3.2).
- The source shows that the separation is preserved by the flow, which is what lets it keep the flow away from neighborhoods of non-optimal measures ([[chizat2018global]], Appendix C.3).
- The source's Theorem 3.3 is the statement for the spheres and Theorem 3.5 the one for the slices; the two versions of the condition are the two readings of this note.
- A support that contains the whole slice of zero output weight satisfies the condition for the slices: every path from one end of the interval of weights to the other passes through weight zero. This is the initialization of the sigmoid case of [[chizat2018global]].
