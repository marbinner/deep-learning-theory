---
type: assumption
summary: "The model was pretrained (or fine-tuned) on sequences of a fixed context length; the wiki's condition for asking length extrapolation, which no cited source states as a condition."
axis: data
source: "[[chen2023extending]]"
locator: "Sections 1 and 2.2"
about: ["[[Positional encoding]]"]
review: draft
---

The model is pretrained, or fine-tuned, on sequences of a fixed context length $n_{\text{train}}$: its training sequences have at most $n_{\text{train}}$ tokens, and none is longer. What happens to a model trained under this condition on inputs of length $n_{\text{new}} > n_{\text{train}}$ is the question of length extrapolation, which the [[Positional encoding|positional encoding]] page collects; the condition is what makes the question well posed. No cited source states the condition as a condition; this is the wiki's own formulation of what the sources' setups assume. [[chen2023extending]] states that the inputs of LLaMA "must be fewer than 2048 tokens" and sets up its experiments with the model trained on a context window of size $2048$, which it writes `L = 2048`; [[liu2023scaling]] states that its models are pretrained with a context length it writes `T_{\text{train}}` and fine-tunes at the same length. Neither says that no training example is longer than the window, so the general condition is stronger than anything any single source says.

```quote
Large language models (LLMs) typically come with a pre-defined context window size. For example, inputs to LLaMA models (Touvron et al., 2023) must be fewer than 2048 tokens. [...] Ideally, we want to see the model trained on a context window of size $L=2048$ to still work reasonably well on longer context window, but may not have the capability to leverage information that appears beyond $L$.
```

> [!notation]
> - $n_{\text{train}}$ — the context length the model was pretrained or fine-tuned at, in tokens.
> - $n_{\text{new}}$ — the length of the sequences the model is evaluated on, in tokens.

## Remarks

- The condition is on the data alone: it says nothing about the positional encoding the model uses, and every statement on this page that concerns extrapolation holds under it whatever the encoding.
- The method that keeps the indices inside the range the model was pretrained on, [[chen2023extending]]'s [[Position interpolation]], does not remove the condition: it fine-tunes at the longer length, so the model is still pretrained on a fixed window.
- The general condition is the wiki's formulation. The sources state fixed training windows in their setups and nothing about what is or is not in a training example; a weaker condition would ask only that the training sequences be bounded in length, and a stronger one that no example approach the window. Nothing in the sources states either, so neither is written here.