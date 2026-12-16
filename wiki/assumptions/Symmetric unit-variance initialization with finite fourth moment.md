---
type: assumption
summary: "Unscaled weight entries are independent draws from a symmetric distribution with a density, unit variance and finite fourth moment; hidden weights and the readout are scaled by inverse square roots of layer widths, and biases are zero."
axis: initialization
source: "[[hanin2019finite]]"
locator: "Section 2, Equation (4)"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The network is a fully connected ReLU network of depth $L$ with hidden widths $m_1,\ldots,m_{L-1}$, input dimension $d$ (with $m_0=d$), scalar linear output layer and biases initialized to zero. Its hidden layers use weight matrices scaled by $(2/m_{l-1})^{-1/2}$ for $l=1,\ldots,L-1$, and its output layer uses a weight matrix scaled by $(1/m_{L-1})^{-1/2}$. The entries of the unscaled weight matrices are independent draws from a probability measure $\mu$ on $\mathbb{R}$ that has a density with respect to Lebesgue measure and satisfies

$$\mu \text{ symmetric about } 0, \qquad \mathbb{E}_{w \sim \mu}[w^2] = 1, \qquad \mathbb{E}_{w \sim \mu}[w^4] < \infty.$$

```quote
Consider a ReLU network $\mathcal{N}$ with input dimension $n_{0}$, hidden layer widths $n_{1},\ldots,n_{d-1}$, and output dimension $n_{d}=1$. We will assume that the output layer of $\mathcal{N}$ is linear and initialize the biases in $\mathcal{N}$ to zero. [...] $\mu$ is a fixed probability measure on ${\mathbb{R}}$ that we assume has a density with respect to Lebesgue measure and satisfies: [...] $\mu\text{ is symmetric around }0,\qquad\Var[\mu]~=~1,\qquad\int_{-\infty}^{\infty}x^{4}d\mu(x)~=~\mu_{4}<\infty.$
```

> [!notation]
> - $\mu$ — the probability distribution of each weight entry at initialization.

## Remarks

- The source says the three moment conditions hold for virtually all standard network initialization schemes.
- The source writes $d$ for the depth, $n_j$ for layer widths and $n_0$ for the input dimension; this wiki writes $L$ for depth, $m_j$ for widths and $d$ for the input dimension.
- The biases are zero but remain trainable parameters.
