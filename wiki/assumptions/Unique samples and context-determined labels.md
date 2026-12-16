---
type: assumption
summary: Training samples are distinct for ResNets, and for transformers two identical contexts in different sequences have the same class label.
axis: [data, target]
source: "[[sukenik2025neural]]"
locator: "Assumption 4.4"
review: draft
---

For the residual-network architecture every training sample is unique. For the transformer architecture the label is uniquely determined by the context: two identical contexts occurring in two different input sequences are assigned the same class label.

```quote
#### Assumption 4.4 .

For the ResNet architecture, we assume all training samples in $X$ to be unique. For the transformer architecture, we assume the labels $Y$ to be uniquely determined by the context, i.e., two identical contexts in two different input sequences will be assigned the same label.
```

## Remarks

- The condition is data and target jointly: for residual networks it restricts the inputs, while for transformers it restricts the labelling of contexts.
- The source notes that its theorem does not apply to language pretraining where one context can have several different continuations, and that in that setting neural collapse is not to be expected.
