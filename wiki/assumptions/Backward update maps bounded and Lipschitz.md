---
type: assumption
summary: The update maps of the backward pass are bounded or grow with the error signal, and are Lipschitz in the error signal and in the weights and biases, with constants that grow with their norms.
axis: algorithm
source: "[[nguyen2023rigorous]]"
locator: "Assumption 3"
review: draft
---

The update map of the first layer's weight grows at most like one plus the error signal, and is Lipschitz in the error signal and in the weight; the update maps of the weight and of the bias of every hidden layer grow at most like the error signal, and their differences are bounded by a constant times the error signal plus the differences of the inputs; the map that passes the error signal to the layer below grows at most like one plus the error signal times one plus the weight and bias, with a matching perturbation bound; and the map of the output layer is bounded and Lipschitz in its two arguments.

```quote
Assumption 3 ( Backward pass assumptions ) . [...] For $i=2,...,L$, $\sigma_{i}^{\mathbf{w}}$ and $\sigma_{i}^{\mathbf{b}}$ satisfy the following growth bounds:

$$\max\left(\left|\sigma_{i}^{\mathbf{w}}\left(\Delta,w,b,g,h\right)\right|,\;\left|\sigma_{i}^{\mathbf{b}}\left(\Delta,w,b,g,h\right)\right|\right)\leq K\left(1+\left|\Delta\right|\right),$$

as well as the following perturbation bounds: [...] For $i=2,...,L$, $\sigma_{i-1}^{\mathbf{H}}$ satisfies the growth bound:

$$\left|\sigma_{i-1}^{\mathbf{H}}\left(\Delta,w,b,g,h\right)\right|\leq K\left(1+\left|\Delta\right|\right)\left(1+\left|w\right|+\left|b\right|\right),$$

and the perturbation bound: [...] Finally $\sigma_{L}^{\mathbf{H}}$ satisfies:

$$\left|\sigma_{L}^{\mathbf{H}}\left(y,\hat{y},h\right)\right|\leq K,\qquad\left|\sigma_{L}^{\mathbf{H}}\left(y,\hat{y},h\right)-\sigma_{L}^{\mathbf{H}}\left(y,\hat{y}^{\prime},h^{\prime}\right)\right|\leq K\left(\left|h-h^{\prime}\right|+\left|\hat{y}-\hat{y}^{\prime}\right|\right),$$

for ${\cal P}$-almost every $y$.
```

## Remarks

- The source writes the update maps as `\sigma`, with a superscript for the weights, one for the biases and one for the error signal; it writes the error signal as `\Delta`, the gradient signal as `g` and the data distribution as `P`. This note states the condition in words and quotes the source's formulas, which keep its letters. The first layer's map and the full perturbation bounds are left out of the quote with `[...]`; the statement above says what they are.
- These are the regularity conditions under which the source's Theorem 15 is proved; the source says in Remark 6 that they can be relaxed at the expense of further assumptions.
