---
type: assumption
summary: The training documents contain only facts, and every fact has positive probability of being described.
axis: data
source: "[[kalai2024calibrated]]"
locator: "Section 4.1, second factoid assumption"
implies: ["[[Observed factoids are facts]]"]
review: draft
---

The fact distribution $\rho$ of [[Semantic calibration of a language model]] is the distribution of the factoid of a document drawn from the language distribution. The facts are the factoids of positive probability under $\rho$, together with the empty factoid: the training documents consist solely of facts, and every fact has non-zero probability of being described.

```quote
Good-training-data: Second, we assume that the set of facts $F:=\mathrm{supp}(p)\cup\{\bot\}$ where $\mathrm{supp}(p)=\{y\in Y\mid p(y)>0\}=f(\mathrm{supp}(D_{L}))$, i.e., the training data consists solely of facts and every fact has non-zero probability of being described under $D_{L}$.
```

## Remarks

- The condition makes the training data ideal: it contains no falsehood and leaves out no fact. The source says that removing it changes nothing in its results but adds notation, and keeps it for simplicity.
- It fixes the facts as the support of the fact distribution, so the [[Hallucination|hallucinations]] are exactly the factoids that the language distribution never describes.
