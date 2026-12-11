---
type: definition
kind: object
family: initialization
summary: "The initialization that draws each layer's weights uniformly with variance two over the sum of its fan-in and fan-out, which the paper proposes to approximately keep activations and back-propagated gradients at their scale across layers."
axis: initialization
source: "[[Glorot and Bengio 2010]]"
locator: "Section 4.2.1, Eqs. (12) and (16)"
distribution: uniform
variance-scaling: average
depth-scaled: no
review: draft
---

**Glorot initialization**, also called Xavier initialization, draws the weights of each layer $l$ independently from the uniform distribution on the interval from $-\sqrt{6/(m_{l-1}+m_l)}$ to $\sqrt{6/(m_{l-1}+m_l)}$, so that their variance is $2/(m_{l-1}+m_l)$:

$$W^{(l)}_{ij} \sim \operatorname{Unif}\!\left[-\sqrt{\frac{6}{m_{l-1}+m_l}},\, \sqrt{\frac{6}{m_{l-1}+m_l}}\right], \qquad \operatorname{Var}\bigl(W^{(l)}_{ij}\bigr) = \frac{2}{m_{l-1}+m_l},$$

where $m_{l-1}$ is the fan-in of the layer and $m_l$ its fan-out. The variance is the compromise between the fan-in variance $1/m_{l-1}$, which keeps the variance of the activations the same in every layer in the forward pass, and the fan-out variance $1/m_l$, which does the same for the back-propagated gradients; the paper notes that both conditions are satisfied when all layers have the same width.

```quote
As a compromise between these two constraints, we might want to have $\forall i, \operatorname{Var}[W_i] = \frac{2}{n_i + n_{i+1}}$ Note how both constraints are satisfied when all layers have the same width. [...] The normalization factor may therefore be important when initializing deep networks because of the multiplicative effect through layers, and we suggest the following initialization procedure to approximately satisfy our objectives of maintaining activation variances and back-propagated gradients variance as one moves up or down the network. We call it the normalized initialization: $W \sim U\left[-\frac{\sqrt{6}}{\sqrt{n_j+n_{j+1}}}, \frac{\sqrt{6}}{\sqrt{n_j+n_{j+1}}}\right]$
```

## Remarks

- The paper calls the scheme the normalized initialization; it is known as Xavier initialization, which [[Xavier initialization]] records together with the forward-pass case of the same variance argument, with weight variance $1/m_{l-1}$ alone. This note records the compromise between the two directions that the paper proposes.
- The source writes `n_j` for the size of the layer that the weights of layer $j$ take their input from, which is the fan-in, and `n_{j+1}` for the size of the layer above it, the fan-out; the wiki's $m_{l-1}$ and $m_l$ are those two numbers, and $W^{(l)}$ is the weight matrix of the layer, of size $m_l \times m_{l-1}$.
- The derivation of Eq. (12) assumes a linear regime at initialization, weights that are initialized independently, the same variance for every input feature, and a symmetric activation whose derivative is one at zero (Section 4.2.1); the paper says that the linearity hypothesis is violated during training (Section 4.3).
- In the experiments of the paper the biases are initialized to zero (Section 2.3).
