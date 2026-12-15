---
type: definition
kind: object
summary: A family of parametrizations of a fully connected network that fixes how each weight matrix, its initialization and the learning rate are scaled with the width.
axis: initialization
source: "[[yang2021feature]]"
locator: "Section 1, Table 1"
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

An **abc-parametrization** of a fully connected network of $L$ layers and width $m$ is a choice of exponents $\{\alpha_l, \beta_l\}_{l=1}^{L}$ and $\gamma$ such that the weight matrices, their initialization and the learning rate are

$$W^{(l)} = m^{-\alpha_l} w^{(l)}, \qquad w^{(l)}_{ij} \sim \mathcal{N}\bigl(0, m^{-2\beta_l}\bigr), \qquad \text{learning rate } \eta m^{-\gamma},$$

where $w^{(l)}$ are the trainable parameters and $\eta$ does not depend on $m$. The paper states no further restriction on the exponents in the definition, but it considers only the stable abc-parametrizations, those in which the preactivations and activations stay bounded as the width grows; Theorem 3.3 characterizes them by inequalities on the exponents.

```quote
An abc-parametrization is specified by a set of numbers [...] We parametrize each weight as $W^{l}=n^{-a_{l}}w^{l}$ for actual trainable parameter $w^{l}$ [...] We initialize each $w_{\alpha\beta}^{l}\sim\mathcal{N}(0,n^{-2b_{l}})$, and [...] The SGD learning rate is $\eta n^{-c}$ for some width-independent $\eta$.
```

> [!notation]
> - $\alpha_l$ — the exponent that scales the weight matrix of layer $l$: $W^{(l)} = m^{-\alpha_l} w^{(l)}$.
> - $\beta_l$ — the exponent that scales the standard deviation of the initialization of layer $l$.
> - $\gamma$ — the exponent that scales the learning rate: $\eta m^{-\gamma}$.

## Remarks

- The paper writes `n` for the width and `a_l`, `b_l`, `c` for the three exponents, and counts `L` hidden layers, so that its network has $L+1$ weight matrices. This note uses the wiki's counting, in which $L$ counts the output layer, and the letters $\alpha_l$, $\beta_l$, $\gamma$.
- The parametrizations of the literature are members of the family. The neural tangent parametrization has $\alpha_1 = 0$, $\alpha_l = 1/2$ for $l \ge 2$, $\beta_l = 0$ and $\gamma = 0$; the standard parametrization with a learning rate of order $1/m$ has $\alpha_l = 0$, $\beta_1 = 0$, $\beta_l = 1/2$ for $l \ge 2$ and $\gamma = 1$; the mean field parametrization of a network with one hidden layer has $\alpha_1 = 0$, $\alpha_2 = 1$, $\beta_l = 0$ and $\gamma = -1$ (Table 1). The [[Maximal update parametrization (definition)|maximal update parametrization]] has $\gamma = 0$, $\beta_l = 1/2$ for every $l$, $\alpha_1 = -1/2$, $\alpha_l = 0$ for $2 \le l \le L-1$ and $\alpha_L = 1/2$.
- Changing $\alpha_l$ and $\beta_l$ while holding $\alpha_l + \beta_l$ fixed multiplies the gradient of layer $l$ by a constant and leaves the function fixed, so it acts as a per-layer learning rate; the change is compensated in $\gamma$ (Eq. 5).
