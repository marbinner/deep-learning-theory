---
type: assumption
summary: The first hidden layer has at least as many units as training examples, and widths do not increase from the second hidden layer to the output.
axis: architecture
source: "[[jacot2024wide]]"
locator: "Assumption 4.1"
review: draft
---

Write $m_l$ for the width of layer $l$ and $n$ for the number of training examples. The first hidden layer is at least as wide as the training sample and the widths from the second hidden layer upward do not increase:

$$m_1 \ge n, \qquad m_2 \ge m_3 \ge \dots \ge m_L .$$

```quote
We make the following assumption on the pyramidal topology of the network, noting that this requirement is also common in prior work on the loss landscape (Nguyen & Hein, 2017; Nguyen & Hein, 2018). [...] (Pyramidal network topology)
Let $n_{1}\geq N$ and $n_{2}\geq n_{3}\geq\ldots\geq n_{L}.$
```

## Remarks

- The source writes the layer widths as `n_l` and the number of training examples as `N`; this note uses the wiki's symbols $m_l$ and $n$.
- It is one of the three conditions that the gradient-descent theorem of [[jacot2024wide]] places on the architecture, together with [[Activation with derivative between gamma and one]] and the initialization condition.
