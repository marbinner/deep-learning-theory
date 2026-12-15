---
type: definition
kind: object
summary: The scaling of the initialization and of the per-layer learning rates with the width, given by the exponents of Definition 5.1 of the source.
axis: initialization
source: "[[yang2021feature]]"
locator: "Definition 5.1"
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a fully connected network have $L \ge 2$ layers in the counting of this wiki: weight matrices $W^{(1)} \in \mathbb{R}^{m \times d}$, $W^{(l)} \in \mathbb{R}^{m \times m}$ for $2 \le l \le L-1$ and $W^{(L)} \in \mathbb{R}^{1 \times m}$, with $W^{(l)} = m^{-\alpha_l} w^{(l)}$ for trainable parameters $w^{(l)}$. Let each entry of $w^{(l)}$ be drawn at initialization from a normal distribution with variance $m^{-2\beta_l}$, and let stochastic gradient descent use the learning rate $\eta m^{-\gamma}$, with $\eta$ independent of $m$. The **maximal update parametrization** is the choice

$$\gamma = 0, \qquad \beta_l = \tfrac12 \ \text{ for every } l, \qquad \alpha_1 = -\tfrac12, \quad \alpha_l = 0 \ (2 \le l \le L-1), \quad \alpha_L = \tfrac12 .$$

```quote
Definition 5.1 . The Maximal Update Parametrization (abbreviated MUP, or $\mu$P), in the context of an $L$-hidden-layer MLP (Eq. 1), is given by $$c=0,\quad b_{l}=1/2\ \forall l,\quad a_{l}=\begin{cases}-1/2&l=1\\ 0&2\leq l\leq L\\ 1/2&l=L+1.\end{cases}$$
```

> [!notation]
> - $\alpha_l$ — the exponent that scales the weight matrix of layer $l$: $W^{(l)} = m^{-\alpha_l} w^{(l)}$.
> - $\beta_l$ — the exponent that scales the standard deviation of the initialization of layer $l$.
> - $\gamma$ — the exponent that scales the learning rate: $\eta m^{-\gamma}$.

## Remarks

- The paper writes `n` for the width, counts `L` hidden layers so that its network has $L+1$ weight matrices, and writes `a_l`, `b_l`, `c` for the three exponents. This note writes $m$ for the width, counts $L$ layers including the output layer as the notation of the whole wiki does, and writes $\alpha_l$, $\beta_l$ and $\gamma$ for the exponents; the paper's `a_l` for `l` up to its `L` is $\alpha_l$ here, and its `a_{L+1}` is $\alpha_L$ here.
- The scaling is written here as in the source, with each weight matrix split into a width-dependent factor and a trainable parameter. In the equivalent form that keeps the network's forward pass as it is, the first layer is initialized with variance $1/d$, the hidden layers with variance $1/m$ and the output layer with variance $1/m^2$, and the learning rates are $\eta m$ for the first layer and the biases, $\eta$ for the hidden layers and $\eta/m$ for the output layer; [[yang2021tensor]] write it this way (Section 4, Eq. 3, and Table 3 for a general network) and say that it is equivalent to the definition above.
- For a network with one hidden layer, the case $L = 2$ of the exponents above, the parametrization is the mean field parametrization up to a rescaling of the parameters that leaves the function fixed (Section 5.2).
- The definition fixes the scaling of the initialization and the learning rate with the width; that every weight matrix is updated by an amount that does not vanish with the width is a property the paper proves it has, and that no other stable abc-parametrization has (Theorem 5.6), under the paper's Assumption 3.1 on the activation.
