---
type: assumption
summary: The number of classes, the number of synonyms of each feature and the number of training examples are all large, so that only the leading term of an expansion in inverse powers of them is kept.
axis: regime
source: "[[cagnetta2023how]]"
locator: "Section III.2, Eq. (10)"
models: ["[[Random hierarchy model]]"]
review: draft
---

The number of classes $C$, the number of synonyms $q$ of each feature and the number of training examples $n$ are all large, so that the leading term of an expansion in inverse powers of them is kept and the fluctuations that the central limit theorem gives are the ones that matter.

> [!notation]
> - $C$ — the number of classes.
> - $q$ — the number of synonyms of a feature: the number of distinct representations that the rules give it.

```quote
Balancing signal and noise yields the characteristic $P_{c}$ for the emergence of correlations. For large $m$, $n_{c}$ and $P$,
```

## Remarks

- The source writes `m` for the number of synonyms, `n_c` for the number of classes and `P` for the number of training examples; this note writes $q$, $C$ and $n$.
- The condition is on the sizes of the model and of the sample, and it says nothing about the branching factor or the depth, which the derivation keeps fixed.
- The source also computes the signal with an independence assumption on the composition choices, which it then relaxes in Appendix C; that assumption is part of the derivation, not of this condition.
