---
type: assumption
summary: "Thirty-five causal language models: GPT-2 architectures of 50, 125 and 350 million parameters trained on one billion tokens with batches of 4 to 512 and contexts of 32 to 2048 tokens, and six Pythia models."
axis: [architecture, algorithm]
source: "[[aoyama2026predicting]]"
locator: "Section 3.2, Appendix C.2, Table 2"
review: draft
---

The models are 29 [[GPT-2|GPT-2]] architectures trained by the authors and six [[Pythia]] models of 70 million to 6.9 billion parameters.

- The GPT-2 architectures have 2, 12 or 24 layers and 50, 125 or 350 million parameters. Each reads one billion tokens once, with learning rate $5\cdot10^{-4}$, a cosine schedule, warm-up over 1% of the steps and weight decay 0.1.
- The batch size runs from 4 to 512 sequences and the context length from 32 to 2048 tokens. For the smallest model they are varied one at a time, around a context of 1024 and a batch of 16.
- The Pythia models all have batches of 1024 sequences and contexts of 2048 tokens.

```quote
We have trained GPT2-50M models with 18 different batch and context size configurations (Section 5), as well as GPT2-125M and GPT2-350M with 7 different configurations each. However, because we have shown that emergence was not observed in the context sizes of {4, 8, 16}, we exclude those models in this analysis. We finally add 6 Pythia models
```

## Remarks

- The name of the optimizer and the initialization are not given for the GPT-2 models.
- The learning rate is the same in all the authors' runs, so nothing here says how the emergence of a behaviour depends on it.
