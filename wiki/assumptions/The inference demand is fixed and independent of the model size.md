---
type: assumption
axis: regime
summary: Conditioned on the pre-training loss, the inference demand does not depend on the model size and can be estimated before training, so models of equivalent quality see the same requests.
source: "[[sardana2024beyond]]"
locator: "Section 2"
review: draft
---

The inference demand of a language model is a quantity of the deployment, not of the training: the tokens the model generates over its lifetime, summed over its requests. The condition fixes that quantity before the model exists: conditioned on the pre-training loss, the demand does not depend on the model size and can be estimated prior to training, so models of equivalent quality but different parameter counts see the same requests. The allocation results that hold under it optimize the training and the inference cost together at a fixed demand.

```quote
we assume that conditioned on pre-training loss, inference demand is independent of model size and token count. In other words, models of equivalent quality but different parameter counts will see the same requests.
```

## Remarks

- The source notes that the condition can fail in practice: smaller models of equivalent quality may see greater demand, since they can have lower inference latency; the calculation does not price that in (footnote 11 of Section 2).
- The source also notes that the analysis is predicated on practitioners being able to estimate their inference demand prior to training (Section 2).