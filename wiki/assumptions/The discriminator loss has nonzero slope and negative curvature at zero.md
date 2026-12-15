---
type: assumption
summary: The function applied to the discriminator's score has nonzero first derivative and negative second derivative at zero.
axis: objective
source: "[[mescheder2018which]]"
locator: "Assumption II"
review: draft
---

The function $\chi$ applied to the discriminator's score in the generalized GAN objective satisfies

$$\chi'(0)\ne 0 \qquad \text{and} \qquad \chi''(0)<0.$$

The source states this as Assumption II of its general convergence theorem; it excludes the linear Wasserstein GAN loss $\chi(t)=t$, for which $\chi''(0)=0$, and is satisfied by the negated logistic loss.

```quote
Like Nagarajan & Kolter (2017), we assume that $f$ satisfies
the following property:

#### Assumption II .

We have $f^{\prime}(0)\neq 0$ and $f^{\prime\prime}(0)<0$.
```

> [!notation]
> - $\chi$ — the real-valued function applied to the discriminator's score; the source writes it `f`.

## Remarks

- The source states its convergence proof first under this assumption and then extends it to $\chi(t)=t$ in Remark D.7 with a modified discriminator manifold condition.
- This is the same curvature condition on the loss that appears in Assumption II of [[nagarajan2017locally]], written there for the generalized GAN objective with a concave loss function.
- The assumption is used to ensure that the discriminator's own update is locally contracting in the directions transverse to the manifold of optimal discriminator parameters.
