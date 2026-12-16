---
type: definition
kind: object
summary: "A five-state hidden Markov process over the tokens {0, 1} many of whose belief states are degenerate in their next-token predictions; its mixed-state presentation has 36 belief states in a 4-simplex."
source: "[[shai2024belief]]"
locator: "Section 3.2"
axis: data
review: draft
---

The **RRXOR process** (Random–Random–XOR) is a five-state [[Edge-emitting hidden Markov model|edge-emitting hidden Markov model]] over the token vocabulary $\{0, 1\}$ with zero pairwise correlation between its tokens but higher-order structure. Its [[Mixed-state presentation]] has $36$ distinct belief states, which lie in a $4$-simplex, and many of them are degenerate in their optimal next-token predictions: distinct belief states with the same next-token distribution. The source trains a transformer on data from this process and finds the belief geometry recoverable only from the concatenation of the residual streams of all its layers.

```quote
The Random–Random–XOR (RRXOR) process, shown in Figure 7A, has these types of degeneracies [...]. The MSP of the RRXOR process has 36 distinct belief states, and can be geometrically represented in a 4-simplex.
```

## Remarks

- The token-labeled transition matrices of the process used in the source's experiments are given in its Appendix A.3.
- The process has infinite Markov order: no finite window of past tokens determines the next-token distribution, which is why its belief states carry information beyond the next token ([[shai2024belief]], Section 4.4).
- The source cites Riechers and Crutchfield (2018), reference [28], for the process and its degeneracies; the source also reports that the RRXOR and Mess3 processes have infinite Markov order (Section 4.4).