---
type: assumption
summary: The moments of the initial parameters of a layer grow no faster than the square root of their order times a fixed constant, so the initialization has sub-Gaussian-type tails.
axis: initialization
source: "[[nguyen2023rigorous]]"
locator: "Assumption 5"
review: draft
---

The initial parameters of every layer have moments that grow no faster than the square root of their order times a fixed constant: for every order at least one, the order-th root of the expectation of the order-th power of an initial weight or bias is at most a constant times the square root of the order.

```quote
Assumption 5 (Initialization) . The functions $w_{i}^{0}$ and $b_{i}^{0}$ of the neuronal embedding satisfy the conditions:

$\displaystyle\max_{2\leq i\leq L}\sup_{m\geq 1}\frac{1}{\sqrt{m}}\mathbb{E}\left[\left|w_{i}^{0}\left(C_{i-1},C_{i}\right)\right|^{m}\right]^{1/m} \leq K,$

$\displaystyle\max_{2\leq i\leq L}\sup_{m\geq 1}\frac{1}{\sqrt{m}}\mathbb{E}\left[\left|b_{i}^{0}\left(C_{i}\right)\right|^{m}\right]^{1/m} \leq K,$

$\displaystyle\sup_{m\geq 1}\frac{1}{\sqrt{m}}\mathbb{E}\left[\left|w_{1}^{0}\left(C_{1}\right)\right|^{m}\right]^{1/m} \leq K.$
```

## Remarks

- The source writes the initial weight and bias functions as `w_i^0` and `b_i^0`, the draws of the neurons as `C_{i-1}, C_{i}` and the bound as `K`; this note quotes its words and keeps them. The source's bounds hold for every order and for the weights and biases of every layer, the first layer's weight with the square root of the order replaced by one.
- A bounded initial parameter distribution meets the condition, as does a Gaussian one. The source says that following its coupling procedure, this assumption makes the initialization of the mean-field ODEs bounded in its own norm (Assumption 5, last paragraph).
