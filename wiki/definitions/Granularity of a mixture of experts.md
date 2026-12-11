---
type: definition
kind: quantity
summary: "The ratio of the hidden dimension of a dense feed-forward layer to the hidden dimension of one expert: how many smaller experts replace one feed-forward layer."
source: "[[krajewski2024scaling]]"
locator: "Section 4, Eq. (3)"
review: draft
---

The **granularity** of a mixture of experts is the factor by which each expert is narrower than the feed-forward layer it replaces,

$$G = \frac{h_{\mathrm{ff}}}{h_{\mathrm{expert}}},$$

where $h_{\mathrm{ff}}$ is the hidden dimension of the feed-forward layer of the dense model and $h_{\mathrm{expert}}$ the hidden dimension of one expert. A layer of granularity $G$ has $G$ times as many experts, each $G$ times narrower, and a token is routed to $G$ of them, so the number of active parameters is unchanged. The number of experts of a layer is the granularity times the expansion rate, which is the ratio of the parameters of the routed layer to those that process one token.

> [!notation]
> - $G$ — the granularity: the ratio of the hidden dimension of the dense feed-forward layer to that of one expert.
> - $h_{\mathrm{ff}}$ — the hidden dimension of the feed-forward layer of the dense model. The source writes `d_{\text{ff}}`; this note avoids $d$, the input dimension.
> - $h_{\mathrm{expert}}$ — the hidden dimension of one expert. The source writes `d_{\text{expert}}`.

```quote
Let $d_{\text{expert}}$ be the hidden dimension of a single expert. Granularity is defined as $$G=\frac{d_{\text{ff}}}{d_{\text{expert}}}.$$ In other words, granularity denotes the multiplier factor for the change in the size of an expert from the original standard model, defined as $G=1$. In this work, we investigate $G>1$ where experts are smaller than in the standard layer.
```

## Remarks

- The source writes the hidden dimensions `d_{\text{ff}}` and `d_{\text{expert}}`; they are written $h_{\mathrm{ff}}$ and $h_{\mathrm{expert}}$ here because $d$ is the input dimension in this wiki.
- Granularity is not the number of experts: the source fixes the expansion rate, the ratio of the total parameters of a routed layer to the active ones, and lets the granularity decide how many experts there are, since the number of experts is the granularity times the expansion rate.
- A granularity of one is the conventional layer, in which an expert has the width of the feed-forward layer it replaces.
