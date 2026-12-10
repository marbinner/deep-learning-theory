---
type: result
summary: A rectified network with input dimension one and L hidden layers of widths m_l at least 3 has exactly the product of one plus each width linear regions at most, and a construction attains it.
rigor: proved
kind: theorem
provenance: published
source: "[[serra2018bounding]]"
locator: "Theorem 7"
assumes: ["[[Rectified linear activation]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Linear regions of ReLU networks]]"]
uses: ["[[Linear region]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a [[Multilayer perceptron|multilayer perceptron]] with [[Rectified linear activation|rectified linear]] activation, input dimension $d = 1$, $L$ hidden layers, and every hidden width $m_l \ge 3$. The maximal number of [[Linear region|linear regions]] of the computed function is exactly

$$\prod_{l=1}^{L} (m_l + 1).$$

```quote
#### Theorem 7 .

Consider a deep rectifier network with $L$ layers, $n_{l}\geq 3$ rectified linear units at each layer $l$, and an input of dimension 1. The maximal number of regions of this neural network is exactly $\prod_{l=1}^{L}(n_{l}+1)$.
```

## Proof

The source proves it in Section 3.2 and Appendix D. The upper bound is [[The number of linear regions of a rectified network is at most a product of binomials]] specialized to $d = 1$, where it reduces to $\prod_l (m_l + 1)$. The construction replicates $m_l + 1$ regions at each layer instead of $m_l$ as in [[montufar2014number]], by keeping the image of every region of dimension one, which is what the one-dimensional case allows.

## Remarks

- The source writes a layer width as `n_l`; this wiki writes it as $m_l$.
- The width condition $m_l \ge 3$ is the source's; the theorem is exact, so it pins the maximum in the one-dimensional case: it is the upper bound of Theorem 1 simplified to $d = 1$, where Theorem 1 is tight when $L = 1$.
- The count is the maximum over the parameters, attained by a construction; it is not the typical count of a random network, which [[hanin2019complexity]] shows grows only linearly in the number of neurons at initialization.
- The source notes that the construction differs from the one in [[montufar2014number]] by one additional region per layer, obtained by keeping the dimension of the image of every region as large as possible (Section 3.2).