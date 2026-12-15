---
type: definition
kind: object
summary: The task of recovering the initial token at a designated source position from the final token of the causal self-attention dynamics, scored by nearest-codeword accuracy averaged over prompts.
axis: target
source: "[[duerinckx2026kinetic]]"
locator: "Section 1, Eqs. (1.4)–(1.5)"
review: draft
---

**Retrieval of a source token by causal self-attention dynamics** is the retrieval task in which one token position $\lceil \sigma_0 N\rceil$ is designated the source, and the decoder reads the final token's state after layer time $\tau$ and returns the nearest codeword in a fixed vocabulary of $M$ evenly spaced angles on the circle. The prediction accuracy is the probability that the returned codeword equals the source token's initial value, and the soft accuracy replaces the indicator of a correct recovery by a periodic Gaussian score. The task is the paper's minimal model of retrieving a relevant fact placed at a source position in a prompt.

```quote
To connect the dynamics with plots such as Figure 1, we use a minimal decoder, which is a stripped-down version of the retrieval task in [26]: one singles out a relevant source position and asks whether the final output token recovers it. [...] We encode an input token [...] Given the last hidden state [...] the decoder returns the nearest codeword
```

> [!notation]
> - $N$ — the number of tokens in the sequence.
> - $M$ — the vocabulary size, the number of evenly spaced codewords on the circle.
> - $\sigma_0$ — the normalized source position in $(0,1]$, with source index $\lceil \sigma_0 N\rceil$.
> - $\tau$ — the layer time of the dynamics, the source's `t`.

## Remarks

The source evaluates the soft accuracy averaged over the statistical ensemble of random initial token configurations, and Theorem 1.3 proves its leading correction in $1/N$ is U-shaped in the source position $\sigma_0$. The task is a toy retrieval task and does not involve relevance or distracting documents.
