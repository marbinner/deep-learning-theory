---
type: assumption
summary: The training set contains the same number of examples in every class.
axis: data
source: "[[papyan2020prevalence]]"
locator: "Section 2.4"
review: source-checked
checked-by: "Claude Fable 5.2"
---

The training set is balanced: every class has the same number of training examples, $N$.

> [!notation]
> - $N$ — the number of training examples in a class.

```quote
More concretely, consider a balanced dataset, having exactly $N$ training examples in each class, $\bigcup_{c=1}^{C}\{{\bm{x}}_{i,c}\}_{i=1}^{N}$, where ${\bm{x}}_{i,c}$ denotes the $i$-th example in the $c$-th class.
```

## Remarks

[[mixon2022neural]] and [[zhu2021geometric]] state their results under this condition, and so does [[fang2021exploring]] for its finding that neural collapse occurs in its model. The other finding of [[fang2021exploring]] is for classes of two different sizes: the classifiers of the smaller classes collapse to a single vector once the ratio of the two sizes is large enough.
