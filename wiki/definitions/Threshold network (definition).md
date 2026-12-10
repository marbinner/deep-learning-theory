---
type: definition
kind: object
aliases: [Threshold network, Binary-threshold network]
summary: A feed-forward network whose activation outputs one when its argument is at least zero and zero otherwise.
axis: architecture
source: "[[rajput2021]]"
locator: "Sections 1 and 3"
review: draft
---

A **threshold network** is a feed-forward network whose activation is the threshold function: each unit outputs

$$\mathbf{1}[w^\top x + b \ge 0]$$

for its weights, bias and input. The output is $1$ when the argument is at least zero and $0$ otherwise, so the network computes a function from $\mathbb{R}^d$ to $\{0, 1\}$. The source writes the activation as the indicator of the argument being at least zero.

```quote
In this work, we will consider feed forward neural networks $f:{\mathbb{R}}^{d}\to\{0,1\}$ of the form

$\displaystyle f({\bm{x}}):=\sigma(b_{L}+{\bm{w}}_{L}^{\top}\sigma({\bm{b}}_{L-1}+{\bm{W}}_{L-1}\sigma({\bm{b}}_{L-2}+{\bm{W}}_{L-2}\sigma(\dots\sigma({\bm{b}}_{1}+{\bm{W}}_{1}{\bm{x}})\dots)))),$

where $\sigma(\cdot)$ is the threshold activation. [...] the threshold activation function, i.e., $\sigma(z)={\bf 1}_{z\geq 0}$, prohibits neurons from passing ‘amplitude information’ to the next layer.
```

## Remarks

- The threshold activation discards the magnitude of its argument: a unit outputs the same value whether its argument is barely positive or very large. This is what makes threshold networks harder to analyze than ReLU networks, and why memorization constructions for them are more involved.
- The source writes the network with $L$ layers, the last layer a single neuron with bias $b_L$ and weight vector $w_L$. The definition above is the family; a result about one size of network names that size.
