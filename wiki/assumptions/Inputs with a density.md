---
type: assumption
axis: data
summary: The distribution of the inputs on the input space has a density with respect to Lebesgue measure.
source: "[[phuong2021towards]]"
locator: "Section 3"
review: draft
---

The distribution $\mathcal{D}$ of the inputs on $\mathbb{R}^d$ has a density.

```quote
Let $\mathcal{X}\subseteq\mathbb{R}^{d}$ be the input space, $\mathcal{Y}=\{0,1\}$ the label space, and $P_{\mathbf{x}}$ the probability distribution of inputs. We assume $P_{\mathbf{x}}$ has a density.
```

## Remarks

- A density rules out inputs that lie on a lower-dimensional set, so a transfer set of $n \ge d$ inputs is almost surely of full rank and spans the input space.
- This is the condition under which the distilled student of [[A distilled linear student recovers the teacher's weight vector]] is the projection of the teacher's weight vector onto the span of the transfer set.
