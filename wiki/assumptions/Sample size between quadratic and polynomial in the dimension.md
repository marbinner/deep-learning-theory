---
type: assumption
summary: "The sample size lies between a constant times d squared and d to a power alpha over a constant for some alpha greater than two, with d larger than the square root of k times log k."
axis: regime
source: "[[shah2020pitfalls]]"
locator: "Theorem 1"
review: draft
---

The input dimension $d$, number of hidden units $k$ and number of examples $n$ satisfy $n\in[cd^2,d^\alpha/c]$ for some $\alpha>2$, $d>\Omega(\sqrt{k}\log k)$ and $k=O(d^2/\log d)$, so the sample size is at least quadratic and at most polynomial in the dimension.

```quote
Let $\{(x^{i},y^{i})\}^{m}_{i=1}$ denote i.i.d. samples from LSN where $m\in[cd^{2},d^{\alpha}/c]$ for some $\alpha>2$.
Then, given $d>\Omega(\sqrt{k}\log k)$
```

> [!notation]
> - $\alpha$ — the exponent bounding the sample size from above, greater than two.
> - $c$ — a positive constant.

## Remarks

The source also states in its remarks that the result holds for over-parameterized networks with $k=O(d^2/\log d)$.
