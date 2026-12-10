---
type: assumption
summary: Every hidden layer of a rectified network is at least as wide as the input dimension, so the input can be folded into disjoint blocks that each layer can copy.
axis: architecture
source: "[[montufar2014number]]"
locator: "Section 3.2"
review: draft
---

A [[Multilayer perceptron|multilayer perceptron]] with [[Rectified linear activation|rectified linear]] activation and input dimension $d$ has every hidden width at least $d$: $m_l \ge d$ for $l = 1, \dots, L$.

```quote
We can generalize the construction described above to the case of a deep rectifier network with $n_{0}$ inputs and $L$ hidden layers of widths $n_{i}\geq n_{0}$ for all $i\in\left[L\right]$.
```

## Remarks

- The source writes the input dimension as `n_0` and a hidden width as `n_i`; this wiki writes the input dimension as $d$ and the width of layer $l$ as $m_l$.
- The condition is what the folding construction of [[montufar2014number]] assumes: the construction partitions the units of a layer into groups of $d$ that each hold one block of $d$ input coordinates, so a layer of width $d$ or more can map the $d$ inputs into $\lfloor m_l/d \rfloor$ disjoint blocks of $d$ coordinates each, and the construction repeats this fold once per hidden layer. The source gives no construction for layers narrower than $d$.
- It is a width condition only; it says nothing about the depth, the output width or the values of the weights. The result that uses it, [[Linear regions of a folded rectifier network grow exponentially in depth]], is a worst case over the weights of the construction, so the condition restricts the architecture the construction is built on, not the parameters.
- A related condition, [[Hidden layers no narrower than the input or the output]], restricts the widths relative to both the input and the output of a deep linear network, for a different purpose: keeping the network's map from being rank deficient.