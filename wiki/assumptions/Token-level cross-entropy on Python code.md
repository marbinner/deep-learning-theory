---
type: assumption
summary: The target of each prediction is one token of a sequence of Python source code, and the loss is the cross-entropy in nats per token.
axis: target
source: "[[hernandez2021scaling]]"
locator: "Section 1.2"
review: draft
---

The target of each prediction is one token of a sequence of Python source code, and the loss is the cross-entropy in nats per token, averaged over the tokens in a context. The condition says nothing about the architecture, the optimizer, or the corpus beyond its being Python.

```quote
$L$ - the cross-entropy loss in nats per token, averaged over the tokens in a context.
```

## Remarks

- The source measures the loss in nats per token, so the target is one token and the loss of a sequence is the average over its tokens.
- The condition is met by a language model trained on Python, whatever its size; the sizes that were tried are a condition on the regime.
