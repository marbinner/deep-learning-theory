---
type: assumption
summary: The input dimension, the width of every hidden layer and the output dimension are the same number, and the results under this condition take it to infinity.
axis: regime
source: "[[wu2026estimating]]"
locator: "Section 2.1, Section 2.3 and Section 5"
review: draft
---

The input dimension, the width of every hidden layer and the output dimension are one and the same number, the width $m$: $m_0 = m_1 = \dots = m_L = m$, with $m_0$ the input dimension and $m_L$ the output dimension. The results that hold under this condition take $m$ to infinity with the depth $L$ and the activation functions held fixed.

```quote
We consider MLPs with equal input dimension, output dimension, and hidden dimensions, and without a final activation function. [...] recall that we treat the number of hidden layers $L$ as a constant in our asymptotics
```

## Remarks

- The source writes `L` for the number of hidden layers, so its weight matrices run from $1$ to `L+1` and its dimensions from $m_0$ to $m_{L+1}$. This wiki writes $L$ for the depth, which counts the output layer, so the network the source calls $L$ hidden layers is depth $L$ here and its output dimension is $m_L$; the quote keeps the source's `L`.
- This is not [[wide hidden layers]], which holds the input dimension, the output dimension and the number of samples fixed while the hidden widths grow. Here the input dimension grows with the width, so a statement under this condition says nothing about a network of fixed input dimension.
- [[wu2026estimating]] needs it because its cumulants are taken over a Gaussian input of the same dimension as the width: the central limit theorem that makes a layer's preactivation nearly Gaussian is over the units of the layer below, and the input has as many coordinates as the layer has units.
