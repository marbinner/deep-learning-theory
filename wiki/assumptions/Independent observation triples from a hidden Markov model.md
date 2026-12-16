---
type: assumption
summary: "The learner receives independent observation triples drawn from the joint law of three consecutive tokens of a hidden Markov model."
axis: data
source: "[[hsu2012spectral]]"
locator: "Section 4.1"
review: draft
---

The data available to the learning algorithm are independent draws of observation triples from the hidden Markov model: each draw is a triple of three consecutive emitted tokens, and the triples are independent of one another and identically distributed according to the model's joint law.

```quote
Independently sample $N$ observation triples $(x_{1},x_{2},x_{3})$ from the HMM to form empirical estimates $\widehat{P}_{1},\widehat{P}_{2,1},\widehat{P}_{3,x,1}$ $\forall x\in[n]$ of $P_{1},P_{2,1},P_{3,x,1}$ $\forall x\in[n]$.
```

## Remarks

- The source calls independent sampling a convenience for its sample-complexity analysis rather than a requirement of the algorithm ([[hsu2012spectral]], Section 4.1).
- The empirical estimates of the one-, two-, and three-observation probability tables from these triples are the input to the spectral algorithm of the source ([[hsu2012spectral]], Section 4.1).
