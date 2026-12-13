---
type: assumption
summary: The two models of a compared pair are transformers that share one tokenizer, so that their activations can be paired token by token.
axis: architecture
source: "[[lan2024quantifying]]"
locator: "Section 4.1, LLM Models; Limitations"
review: draft
---

The models compared are transformer language models, and each pair of models that is compared shares one tokenizer. The source pairs the features of the two sparse autoencoders by the highest correlation of their activations on the same tokens, which is only defined for models whose tokenizations agree.

```quote
We compare LLMs that use the Transformer model architecture (Vaswani et al., 2017).
We compare models that use the same tokenizer because the highest activation correlation pairing relies on comparing two activations using the same tokens.
```

## Remarks

- The condition is stated as a limit of the method: the source says that it does not perform the analysis on models that use different tokenizers, and that pairing by semantic similarity alone was inconsistent across the examples it tried (Limitations).
- The condition names the architecture part of the setup because it is a property of the models compared — a transformer with a shared tokenizer — and not a property of the training run. The sizes and the training data of the models are not part of it and are not reported by the source.
