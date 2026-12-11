---
type: definition
kind: object
axis: architecture
summary: An autoregressive, decoder-only transformer whose layers are attention layers only, with no MLP layers, no biases and no layer normalization.
source: "[[elhage2021mathematical]]"
locator: "Model Simplifications"
architectures: ["[[Transformers]]"]
assumes: ["[[Residual stream]]"]
review: draft
---

An **attention-only transformer** is an autoregressive, decoder-only transformer whose residual blocks contain attention layers and no MLP layers. The source also drops biases, which can be folded into the weights with a coordinate that is always one, and layer normalization, which up to a variable scaling can be merged into the adjacent weights. The definition keeps the residual stream of the ordinary transformer: each attention layer reads it and adds the outputs of its heads back into it.

```quote
In most parts of this paper, we will make a very substantive change: we focus on “attention-only” transformers, which don't have MLP layers. [...] We also make several changes that we consider to be more superficial and are mostly made for clarity and simplicity. We do not consider biases, but a model with biases can always be simulated without them by folding them into the weights and creating a dimension that is always one. [...] We also ignore layer normalization.
```

## Remarks

- The source studies models of zero, one and two attention layers, typically of 12 heads with 64 dimensions per head and in one explicitly noted example of 32 heads with 128 dimensions per head, a context of 2048 tokens and dense attention (Technical Details, Model Details). The definition is the model class those are instances of; the number of layers and heads is part of a statement's text where it matters.
- The condition restricts the architecture alone. It says nothing about the data, the objective or the training algorithm, and a model that meets it may be trained on any of these.