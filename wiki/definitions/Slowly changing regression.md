---
type: definition
kind: object
summary: "A regression task whose input has a few slow-changing bits, a few random bits and a bias bit, with a target computed by a fixed random threshold network."
axis: [data, target]
source: "[[dohare2023maintaining]]"
locator: "Appendix B, Figure 9 and Table 3"
review: draft
---

**Slowly changing regression** is a regression task on a binary input of dimension $d$, whose last bit is always one, a bias. The first $c$ bits change slowly: after every $T$ examples one of them is chosen at random and flipped, and the bits stay fixed for the next $T$ examples. The next $d - c - 1$ bits are drawn independently at every example. The target is the output of a fixed random network with one hidden layer of threshold units whose weights are each $+1$ or $-1$; the learner sees only the input and the target, and the input distribution changes while the target function stays fixed.

```quote
In Slowly-Changing Regression, the learner receives a sequence of examples. The input for each example is a binary vector of size $m+1$. The input has $f$ slow-changing bits, $m-f$ random bits, and then one constant bit. The first $f$ bits in the input vector change slowly. After every $T$ examples, one of the first $f$ bits is chosen uniformly at random, and its value is flipped.
```

> [!notation]
> - $c$ — the number of input bits that change slowly; the source writes it `$f$`.
> - $T$ — the number of examples for which the slow bits stay fixed before one of them is flipped.
> - $\beta$ — the proportion of its inputs at which a threshold unit of the target network switches on.

## Remarks

- The source's threshold units are linear threshold units: the $i$-th has value one when the input is above a threshold $\theta_i$ and zero otherwise, with $\theta_i = (m + 1) \beta - S_i$, where $\beta \in [0, 1]$ and $S_i$ is the number of its input weights that are negative (Appendix B). The source writes the input dimension as `$m$`, which this wiki reserves for the width, and the number of slow bits as `$f$`, which it reserves for the model.
- In the instance the source uses, the input has 22 bits, 15 of them slow-changing, $T = 10{,}000$, the target network has 100 threshold units and $\beta = 0.7$, and the learner is a network with one hidden layer of five units, so the target is more complex than the learner can represent and the best approximation has to be tracked as the input distribution moves (Table 3).
- The task is the paper's cheapest: the source reports that one run takes about fifteen minutes on a CPU core (Appendix B).
