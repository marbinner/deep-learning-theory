---
type: result
summary: The maximal number of linear regions of a rectified network with L layers and widths m_1 to m_L is at most a sum over layer indices of products of binomial coefficients, a bound tight for one hidden layer.
rigor: proved
kind: theorem
provenance: published
source: "[[serra2018bounding]]"
locator: "Theorem 1"
assumes: ["[[Rectified linear activation]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Linear regions of ReLU networks]]"]
uses: ["[[Linear region]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a [[Multilayer perceptron|multilayer perceptron]] with [[Rectified linear activation|rectified linear]] activation, $L$ layers, $m_l$ units at layer $l$, and input dimension $d$. The maximal number of [[Linear region|linear regions]] of the computed function is at most

$$\sum_{(j_1,\ldots,j_L)\in J} \prod_{l=1}^{L} \binom{m_l}{j_l},$$

where $J$ is the set of integer tuples $(j_1, \ldots, j_L)$ with $0 \le j_l \le \min\{d,\, m_1 - j_1,\, \ldots,\, m_{l-1} - j_{l-1},\, m_l\}$ for every $l = 1, \ldots, L$. The bound is tight when $L = 1$, where it becomes $\sum_{j=0}^{\min\{d, m_1\}} \binom{m_1}{j}$.

> [!notation]
> - $J$ — the set of layer-index tuples $(j_1, \ldots, j_L)$ the sum runs over: $j_l$ counts the units of layer $l$ that are active on a region, and is limited by the widths of the current and the earlier layers.

```quote
#### Theorem 1 .

Consider a deep rectifier network with $L$ layers, $n_{l}$ rectified linear units at each layer $l$, and an input of dimension $n_{0}$. The maximal number of regions of this neural network is at most

$\displaystyle\sum_{(j_{1},\ldots,j_{L})\in J}\prod_{l=1}^{L}\binom{n_{l}}{j_{l}}$

where $J=\{(j_{1},\ldots,j_{L})\in\mathbb{Z}^{L}:0\leq j_{l}\leq\min\{n_{0},n_{1}-j_{1},\ldots,n_{l-1}-j_{l-1},n_{l}\}\ \forall l=1,\ldots,L\}$. This bound is tight when $L=1$.
```

## Proof

The source proves it in Section 3.1 and Appendix A. Each layer's units cut the image of a region into cells whose number is bounded by a binomial coefficient, and the index $j_l$ counts how many of the $m_l$ units of layer $l$ are active on the region; the dimension of the image of a region is non-increasing through the layers, which is what limits $j_l$ by the widths of the earlier layers and gives the set $J$.

## Remarks

- The source writes the input dimension as `n_0` and a layer width as `n_l`; this wiki writes the input dimension as $d$ and the widths as $m_l$.
- The bound is an upper bound on the maximum over the parameters; it is not known to be tight for more than one hidden layer. For a constant input dimension and equal widths it recovers the asymptotic bound $O(m^{Ld})$ first given by [[raghu2017expressive]].
- The bound is sensitive to the placement of narrow layers: subtracting a unit from an early layer decreases the bound more than subtracting the same unit from a later layer, the bottleneck effect the source names (Section 3.1).
- The bound counts the regions of the definition in [[Linear region]]; the source shows its bounds hold also under the activation-pattern definition, which differs only in degenerate cases.