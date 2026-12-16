---
type: definition
kind: procedure
summary: "A statistical query learner restricted to noisy estimates of expectations of a label times a function of the input."
axis: algorithm
source: "[[guo2024agnostic]]"
locator: "Section 1"
review: draft
---

A **correlational statistical query** (CSQ) algorithm is a [[Statistical query algorithm (definition)|statistical query algorithm]] that may query only statistics of the form

$$\mathbb{E}_{(x,y)\sim\mathcal{D}}\big[y\, f(x)\big],$$

for a function $f$ chosen by the algorithm, up to a tolerance $\tau > 0$.

```quote
In fact, we can prove the following strong lower bound for all CSQ algorithms. [...] Our algorithm presents an interesting departure from existing approaches for agnostic learning with zero or restricted bias, which uses gradient descent [24, 3, 21] and other algorithms that fit in the framework of Correlation SQ (CSQ), where the algorithm is only allowed to query values of the form $\E_{(x,y)\sim\mathcal{D}}[yf(x)]$, for some function $f$, up to a tolerance $\tau$.
```

> [!notation]
> - $\tau$ — the tolerance of a correlational statistical query.

## Remarks

- The source notes that many variants of gradient descent under the $L^2$ loss are captured by the correlational statistical query model, while its own algorithm issues queries outside that model ([[guo2024agnostic]], Section 1).
- Statistical query algorithms in general are defined in [[Statistical query algorithm (definition)]], which allows queries of any bounded function of an example.
