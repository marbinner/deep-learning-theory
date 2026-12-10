---
type: result
summary: A rectified network with input dimension d, L hidden layers of equal width m and m at least d computes functions with at least Omega((m/d)^((L-1)d) m^d) linear regions, exponential in the depth.
rigor: proved
kind: theorem
provenance: published
source: "[[montufar2014number]]"
locator: "Theorem 4 and Corollary 5"
assumes: ["[[Rectified linear activation]]", "[[Hidden layers at least as wide as the input]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Linear regions of ReLU networks]]"]
uses: ["[[Linear region]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a [[Multilayer perceptron|multilayer perceptron]] with [[Rectified linear activation|rectified linear]] activation, input dimension $d$, $L$ hidden layers, and every hidden width $m_l = m \ge d$. There exist settings of the weights and biases for which the computed function has at least

$$\Bigl(\prod_{i=1}^{L-1} \bigl\lfloor m/d \bigr\rfloor^{d}\Bigr) \sum_{j=0}^{d} \binom{m}{j}$$

[[Linear region|linear regions]], and in particular at least $\Omega\bigl((m/d)^{(L-1)d}\, m^{d}\bigr)$ of them: the number grows exponentially in the depth $L$ and polynomially in the width $m$.

```quote
We can generalize the construction described above to the case of a deep rectifier network with $n_{0}$ inputs and $L$ hidden layers of widths $n_{i}\geq n_{0}$ for all $i\in\left[L\right]$. We obtain the following lower bound for the maximal number of linear regions of deep rectifier networks: [...] The maximal number of linear regions of the functions computed by a neural network with $n_{0}$ input units and $L$ hidden layers, with $n_{i}\geq n_{0}$ rectifiers at the $i$-th layer, is lower bounded by

$$\left(\prod_{i=1}^{L-1}\left\lfloor\frac{n_{i}}{n_{0}}\right\rfloor^{n_{0}}\right)\sum_{j=0}^{n_{0}}{n_{L}\choose j}.$$ [...] A rectifier neural network with $n_{0}$ input units and $L$ hidden layers of width $n\geq n_{0}$ can compute functions that have $\Omega\left(\left(\kern 1.00006pt{}^{n}\kern-3.00003pt/\kern-1.00006pt_{n_{0}}\right)^{(L-1)n_{0}}n^{n_{0}}\right)$ linear regions.
```

## Proof

The source proves it in Section 3.1 by an explicit construction. One hidden layer maps the $d$ inputs into $\lfloor m/d \rfloor$ disjoint blocks of $d$ coordinates, each block a copy of the input folded into a hypercube; a deeper layer then replicates the computation of the previous layer on each of the $\lfloor m/d \rfloor^{d}$ blocks, and the last layer contributes the Zaslavsky count $\sum_{j=0}^{d}\binom{m}{j}$ of a single hidden layer. The regions of the constructed network are counted by multiplying the number of replicas per layer.

## Remarks

- The source writes the input dimension as `n_0`, a hidden width as `n_i`, and the width of the last hidden layer as `n_L`; this wiki writes the input dimension as $d$ and the widths as $m_l$, and takes all widths equal to $m$ as the corollary does.
- The statement is a lower bound on the maximum over the parameters, attained by one explicit family of weights, not a bound on every network and not the typical count of a random one. [[hanin2019complexity]] shows that at initialization the expected count along a line grows only linearly in the number of neurons, so the exponential growth needs very special weights.
- The width condition [[Hidden layers at least as wide as the input]] is what the theorem assumes: the construction of Theorem 4 is built for widths $m_l \ge d$, and the source gives no construction for narrower layers.
- The bound counts the regions of the constructed network, which are maximal connected sets on which the function is linear, as in [[Linear region]].