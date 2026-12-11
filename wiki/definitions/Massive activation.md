---
type: definition
kind: property
summary: An activation of a hidden state whose magnitude surpasses 100 and is at least or around 1,000 times the median magnitude of that hidden state.
source: "[[sun2024massive]]"
locator: "Section 2"
review: draft
---

An **activation** is one entry $h^{(l)}_{t,j}$ of the hidden state after a layer of a transformer: the value of feature $j$ at token position $t$. A **massive activation** is an activation whose magnitude surpasses 100 and is at least or around 1,000 times the median magnitude of its hidden state. The source states the threshold as a loose and broad criterion, chosen so that it identifies the same few activations across models, and not as a sharp boundary.

```quote
We also provide a loose but broad definition: an activation qualifies as a massive activation if its magnitude surpasses 100 and is at least or around 1,000 times larger than the median magnitude of its hidden state. We find this criterion to effectively identify these activations of interest across various LLMs, which are emphasized in bold in Table 1.
```

> [!notation]
> - $T$ — the number of token positions in the input sequence.
> - $h^{(l)}$ — the hidden state after layer $l$: the matrix in $\mathbb{R}^{T \times m_l}$ whose row $t$ holds the activations at token position $t$.

## Remarks

- The source counts as activations the entries of the hidden state after the residual sum, $H^{(l)} = H^{(l-1)} + \mathcal{F}_l(H^{(l-1)})$, and not the intermediate states inside the attention or MLP block (Section 2).
- The definition is a criterion on one hidden state, so the same feature dimension may hold a massive activation at one layer and not at another. The statements on this page name the layers and positions at which they were found.
- The median in the criterion is the median of the magnitudes of all entries of that hidden state, over tokens and features.
