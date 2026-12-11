---
type: result
summary: Freezing a distilled routing strategy lowers the validation perplexity of BASE Layer by 0.63, and disabling the second training stage of StableMoE costs it 0.20 perplexity.
rigor: empirical
provenance: published
source: "[[dai2022stablemoe]]"
locator: "Section 4.4.2, Table 5"
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, algorithm, regime]
about: ["[[Expressivity of mixture of experts]]"]
review: draft
---

Equipping BASE Layer with a stable routing strategy — distilling its routing into a lightweight router in the first 6K training steps and freezing the distilled router for the rest of training — lowers the validation perplexity of BASE Layer by 0.63. The converse holds for StableMoE itself: disabling its second training stage, and training as in the first stage alone, raises its validation perplexity by 0.20 over the full version that freezes the routing strategy. The source reads both as support that the fixed routing strategy, which addresses the [[Routing fluctuation sends the same input to different experts along training|routing fluctuation problem]], brings better performance to mixture-of-experts transformers.

```quote
As shown in Table 5, the fixed routing strategy decreases the validation perplexity of BASE Layer by 0.63.
On the other hand, we attempt to disable the training stage 2 in StableMoE and always train the model as in training stage 1.
As a result, the validation perplexity of StableMoE becomes 0.20 higher than the full version that has a fixed routing strategy.
These two cases support that the fixed routing strategy, which addresses the routing fluctuation problem, can bring better performance for MoE-based Transformers.
```

## Method

The source runs two ablations on language modelling: BASE Layer with a distilled frozen router instead of its learned one, and StableMoE with its second training stage disabled. Both compare the validation perplexity of the trained model against the baseline, with the routing strategy of the first stage distilled from word embeddings over the first 6K steps.

## Remarks

- The finding is what the source reports for these two models at the scales it ran; the gains are ablations, not a statement about every routing strategy.
- The perplexity differences are small (0.20 to 0.63); the source does not report variance or significance.
- The result concerns training dynamics: it says the frozen strategy helps the model that is trained, not that the frozen strategy changes what the architecture can represent.