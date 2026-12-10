---
type: assumption
summary: The weight matrix of the linear model that the in-context examples are fitted with starts at zero, so the first layer update is exactly one step of gradient descent from that start.
axis: initialization
source: "[[vonoswald2023transformers]]"
locator: "Appendix A.8, Eq. (46)"
review: draft
---

The weight matrix $W_0$ of the underlying linear model $y = W_0 x$ is initialized at zero, $W_0 = 0$, before the attention layer acts on the tokens. The source states it as a choice that makes the equivalence exact — "when choosing $W_{0}=0$" — and notes that in their experiments the condition is approximately met when the attention weights are initialized to small values.

```quote
Interestingly, when choosing $W_{0}=0$, we furthermore see that a single self-attention layer or Transformer block can be regarded as doing nonparametric kernel smoothing $\hat{y}=\sum_{i=1}^{N}y_{i}k(x_{i},x_{\text{test}})$ based on the data given in-context (Nadaraya, 1964; Watson, 1964).
```

## Remarks

- The source's experiments initialize the attention weights to small values and check that $W_0 \approx 0$ then holds (their Section 2, the "Full self-attention" bullet after Proposition 1); the assumption is exact in the construction and approximate in training.
- A related note, [[Zero initialization]], states the same condition for the parameters of a least squares model in [[hastie2022surprises]]; here it is the weight matrix of the model that the attention layer's update reproduces.
- The source writes this matrix `W` with its initial value `W_0`; the wiki's notes call that initial weight matrix $A$, as [[A linear self-attention layer implements one step of gradient descent]] declares.

> [!notation]
> - $A$ — the weight matrix of the linear model that the in-context examples are fitted with.
