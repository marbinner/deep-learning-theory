---
type: assumption
summary: The distribution of the inputs is supported on a ball of radius r.
axis: data
source: "[[bubeck2023universal]]"
locator: "Section 3, after Lemma 3.1"
review: draft
---

The distribution of the inputs is supported on a ball of radius $r$: every input satisfies $\lVert x \rVert \le r$, for a number $r$ that does not depend on the sample.

```quote
Lemma 3.1 shows that when applying Theorem 4 to our class of neural networks one can always take $J=R(WQp)^{D}$ (assuming that the covariate measure $\mu$ is supported on the ball of radius $R$).
```

> [!notation]
> - $r$ — the radius of the ball on which the distribution of the inputs is supported.

## Remarks

- The radius enters the parametrization bound of the source's Lemma 3.1 as a factor, and the bound of [[a deep network that fits smoothly needs on the order of n d parameters]] hides it in a logarithmic factor.
- It is a condition on the support of the distribution and not on its shape: any distribution supported in the ball meets it, including the uniform distribution on the unit sphere, for which $r=1$.
