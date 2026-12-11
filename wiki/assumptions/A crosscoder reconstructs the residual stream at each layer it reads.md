---
type: assumption
summary: A crosscoder reconstructs the residual stream at each layer it is trained on, all 18 layers of the model in the cross-layer experiment and the middle layer of each of the two models in the model-diffing experiment.
axis: target
source: "[[Lindsey et al. 2024]]"
locator: "Section 3.1 and Section 4.3"
review: draft
---

A [[Crosscoder]] reconstructs, at each layer it is trained on, the residual stream activation at that layer: the sum over the layers of the squared error between the reconstruction and the activation is the first term of its loss. The cross-layer experiment trains one on the residual stream of all 18 layers of a model, and the model-diffing experiment trains one on the residual stream of the middle layer of Claude 3 Sonnet and of the base model it was finetuned from, so that a feature has a decoder in each model.

```quote
To explore this question, we first trained a global, acausal crosscoder on the residual stream activations of all layers of an 18-layer model.
```

## Remarks

- The source does not report the corpus from which the activations come, which is why `data` stays among the parts the results do not report.
- The target is the residual stream and not the output of an MLP sublayer, which is the target of a [[Transcoder]]; the source names this as one of the dimensions along which a crosscoder varies (Section 2.1).
