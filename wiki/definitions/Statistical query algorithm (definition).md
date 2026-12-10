---
type: definition
kind: procedure
summary: "A learner that sees the data distribution only through noisy estimates of the expectations of bounded functions, each within a tolerance."
axis: algorithm
source: "[[barak2022hidden]]"
locator: "Appendix A.1"
review: draft
---

A **statistical query algorithm** does not see individual examples. At each step it names a bounded function of an example, and an oracle returns an estimate of that function's expectation over the data distribution, within a tolerance $\tau > 0$. The algorithm may ask any number of such queries, and its cost is measured by the number of queries and by the tolerance.

```quote
In the statistical query (SQ) model (Kearns, 1998), Property (2) implies computational lower bounds. In this model, a learner, rather than having access to examples drawn from the distribution, can query an oracle, which responds with noisy estimates of the query over the distribution. Namely, each iteration the learner outputs a query [...] and the oracle returns some value [...] satisfying $|v_{i}-\mathop{\mathbb{E}}_{(x,y)\sim\mathcal{D}}\left[q_{i}(x,y)\right]|\leq\tau$, for some tolerance parameter $\tau>0$.
```

> [!notation]
> - $\tau$ — the tolerance of a statistical query: the largest error of an answer.

## Remarks

- The source's `q_i` and `v_i` are the query at step $i$ and its answer; this note does not need them, because it states only what a query is and what the answer guarantees.
- A gradient method is a statistical query algorithm when its gradient is estimated from the distribution: the source notes that gradient descent suffers the same lower bound when the accuracy of the gradients is not sufficient (Section 2 and Appendix A.1).