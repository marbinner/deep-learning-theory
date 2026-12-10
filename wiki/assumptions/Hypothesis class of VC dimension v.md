---
type: assumption
summary: The hypothesis class is a set of binary classifiers on the input space whose VC dimension is a given number, the condition of the conditional information bound for empirical risk minimization.
axis: architecture
source: "[[steinke2020reasoning]]"
locator: "Theorem 1.6"
review: draft
---

The hypothesis class is a set of functions from the input space to two labels, and its VC dimension is $v$: no set of $v+1$ inputs is shattered by the class, and some set of $v$ inputs is.

```quote
Let $\mathcal{Z}=\mathcal{X}\times\{0,1\}$ and let $\mathcal{W}=\{h:\mathcal{X}\rightarrow\{0,1\}\}$ be a hypothesis class with VC dimension $d$.
```

> [!notation]
> - $v$ — the VC dimension of the hypothesis class.

## Remarks

- The source writes the VC dimension as `d`; here it is $v$, because $d$ is the input dimension throughout the wiki.
- The VC dimension is a property of the function class, which is why this condition is on the architecture; it is the largest number of points that the class can label in every possible way, the subject of [[VC dimension]].
- The bound of [[Empirical risk minimization over a class of bounded VC dimension has bounded conditional mutual information]] is linear in this number.
