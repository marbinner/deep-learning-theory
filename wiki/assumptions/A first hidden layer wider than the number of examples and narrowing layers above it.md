---
type: assumption
summary: The first hidden layer has at least one more unit than there are training examples, and the widths of the layers above it strictly decrease up to the output.
axis: architecture
source: "[[nguyen2021note]]"
locator: "Theorem 3.1"
review: draft
---

A fully connected network with $L$ layers, of widths $m_1, \dots, m_L$ with $m_L$ the number of outputs, has a first hidden layer with $m_1 \ge n + 1$, where $n$ is the number of training examples. Above it, the widths strictly decrease: $m_2 > m_3 > \dots > m_L$.

```quote
Consider an $L$-layer network. Let Assumption 1.1 and Assumption 1.2 hold. Suppose that $\boxed{n_{1}\geq N+1}$ and $n_{2}>\ldots>n_{L}.$
```

## Remarks

- The source writes the widths as `n_k` and the number of training examples as `N`; this wiki writes $m_l$ and $n$.
- The width condition is on the first hidden layer alone. [[nguyen2019connected]] needed $m_1 \ge 2n$ for the same conclusion (its Theorem 5.1).
