---
type: assumption
summary: The forward maps of the network are Lipschitz, and in the hidden layers grow at most linearly in the weight and bias.
axis: architecture
source: "[[nguyen2023rigorous]]"
locator: "Assumption 2"
review: draft
---

The map of the first layer is Lipschitz in its weight, for almost every input of the data distribution; the map of every hidden layer is bounded by a constant times one plus the norm of the weight and of the bias, and is Lipschitz in the hidden input and in the weight and bias, with a constant that grows with their norms; and the map of the output is Lipschitz in its input.

```quote
Assumption 2 ( Forward pass assumptions ) .

$\phi_{1}$ satisfies:

$$\left|\phi_{1}\left(w,x\right)-\phi_{1}\left(w^{\prime},x\right)\right|\leq K\left|w-w^{\prime}\right|,$$

for all $w,w^{\prime}\in\mathbb{W}_{1}$ and for ${\cal P}$-almost every $x$. For $i=2,...,L$, $\phi_{i}$ satisfies:

$\displaystyle\left|\phi_{i}\left(w,b,h\right)\right|
\displaystyle\leq K\left(1+\left|w\right|+\left|b\right|\right),$

$\displaystyle\left|\phi_{i}\left(w,b,h\right)-\phi_{i}\left(w^{\prime},b^{\prime},h^{\prime}\right)\right|
\displaystyle\leq K\left(1+\left|w\right|+\left|w^{\prime}\right|+\left|b\right|+\left|b^{\prime}\right|\right)\left|h-h^{\prime}\right|
\displaystyle\quad+K\left(\left|w-w^{\prime}\right|+\left|b-b^{\prime}\right|\right),$

for all $w,w^{\prime}\in\mathbb{W}_{i}$, $b,b^{\prime}\in\mathbb{B}_{i}$, and $h,h^{\prime}\in\mathbb{H}_{i-1}$. Finally $\phi_{L+1}$ satisfies:

$$\left|\phi_{L+1}\left(h\right)-\phi_{L+1}\left(h^{\prime}\right)\right|\leq K\left|h-h^{\prime}\right|,$$

for all $h,h^{\prime}\in\mathbb{H}_{L}$.
```

## Remarks

- The source writes the forward map of a layer as `\phi`, its arguments as the weight `w`, the bias `b` and the hidden state `h`, and the weight, bias and hidden space of layer `i` as `W_i`, `B_i`, `H_{i-1}`; it writes the data distribution as `P` and the bound as `K`. This note states the condition in words and quotes the source's formulas, which keep its letters.
- The source says in Remark 6 that these bounds can be relaxed, for instance allowing the hidden maps to grow super-linearly at the expense of further assumptions; this note states the bounds the source's Theorem 15 is proved under.
