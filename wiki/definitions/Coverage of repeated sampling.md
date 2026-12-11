---
type: definition
kind: quantity
summary: "The fraction of problems in a set for which at least one of $k$ independent samples from a model is correct."
source: "[[brown2024large]]"
locator: "Section 2"
review: draft
---

**Coverage of $k$ samples** is the fraction of problems in an evaluation set for which at least one of $k$ samples drawn independently from a model for that problem is a correct solution. A sample counts as correct when a check of the answer says so, such as the unit tests of a coding problem or the correct final answer of a mathematics problem; on a coding benchmark the quantity is the one usually called pass@$k$.

```quote
Coverage: As the number of samples increases, what fraction of problems can we solve using any sample that was generated? [...] Precision: How often can we identify correct samples from our collection of generations?
```

> [!notation]
> - $q$ — the probability that one sample drawn for a problem is correct.

## Remarks

- Coverage counts a problem as solved if any sample is correct, so it is the success rate of a model that always picks the correct sample when there is one. It bounds from above what a real system can achieve with the same samples, and the two coincide only where the correctness of a sample can be checked exactly ([[brown2024large]], Section 2).
- If the $k$ samples for one problem are independent and each is correct with probability $q$, the probability that at least one is correct is $1 - (1 - q)^k$. This is increasing and concave in $k$, and it reaches one only as $k$ grows without bound; the fitted power laws of [[brown2024large]] describe the measured curves over the range of samples they measure, not this expression.
- The quantity is defined for a finite set of problems, and it depends on that set: two evaluation sets of different difficulty have different coverage at the same $k$.
