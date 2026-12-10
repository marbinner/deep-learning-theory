---
type: definition
kind: object
aliases: [Linear region of a piecewise linear function]
summary: A maximal connected subset of the input space on which a piecewise linear function is linear.
source: "[[montufar2014number]]"
locator: "Section 2.1"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $f$ be a [[Rectified linear activation|rectified linear]] network computing a piecewise linear function on $\mathbb{R}^d$. A **linear region** of $f$ is a maximal connected subset of the input space $\mathbb{R}^d$ on which $f$ is linear. For the functions a rectified network computes, each linear region has full dimension $d$.

```quote
A linear region of a piecewise linear function $F\colon\mathbb{R}^{n_{0}}\to\mathbb{R}^{m}$ is a maximal connected subset of the input-space $\mathbb{R}^{n_{0}}$, on which $F$ is linear. For the functions that we consider, each linear region has full dimension, $n_{0}$.
```

## Remarks

- The source writes the input dimension as `n_0` and the output dimension as `m`; this wiki writes the input dimension as $d$. The output dimension is not used anywhere on this page, so it is not given a symbol here.
- The same source notes that the activation boundaries of one unit are hyperplanes, and that the union over the units of one layer is a hyperplane arrangement, so the regions of a single hidden layer are the cells of that arrangement ([[montufar2014number]], Section 2.2).
- A second definition in the literature counts activation patterns instead of maximal connected sets: two adjacent regions with the same linear function are one region under the first definition and two under the second. [[serra2018bounding]] shows the two definitions differ only in degenerate cases and that its bounds hold for both.
- The number of linear regions is a measure of the complexity of the function a network computes, and is the quantity the article [[Linear regions of ReLU networks]] studies.