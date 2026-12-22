---
type: assumption
summary: "The logarithm of the width is of lower order than the eighth root of the smaller of the two numbers of labels of one sign, up to a logarithm, so the width may be exponential in a small power of the sample size."
axis: [regime, target]
source: "[[town2026mildly]]"
locator: "Theorem 3, Section 5"
review: draft
---

Let $n_{+}$ and $n_{-}$ be the numbers of positive and of negative labels, and $\bar n = \min(n_{+}, n_{-})$. As $\bar n$ grows, the width satisfies $\log m = o(\bar n^{1/8} / \log \bar n)$.

```quote
In Theorem 3 on the implicit bias, there is no reference to the width except in the restriction $\log(m)=\lito(\bar{n}^{1/8}/\log(\bar{n}))$.
```

> [!notation]
> - $n_{+}$ — the number of positive labels.
> - $n_{-}$ — the number of negative labels.
> - $\bar n$ — the smaller of the two numbers of labels of one sign.

## Remarks

There have to be many labels of both signs. The condition is an upper bound on the width. A lower bound of the order of $\log n$ is needed for another reason, to fit the sample.
