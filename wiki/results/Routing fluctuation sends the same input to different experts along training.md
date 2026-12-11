---
type: result
summary: In learning-to-route training the target expert of the same input keeps changing along training while only one expert is used at inference; with BASE Layer, 40.9% of tokens have no stable target expert after 20% of training steps.
rigor: empirical
provenance: published
source: "[[dai2022stablemoe]]"
locator: "Section 1, Figure 2"
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, algorithm, regime]
about: ["[[Expressivity of mixture of experts]]"]
review: draft
---

In learning-to-route mixture-of-experts training, the same input may be assigned to different experts along training, while only one expert is activated for it at inference. The source measures this with BASE Layer: the last step at which a token's target expert differs from its final step falls after 20% of all training steps for 40.9% of the tokens in the validation set, after half of the training for 29.1%, and after 80% of the training — nearing the end — for 15.4%. The paper argues the fluctuation harms sample efficiency, because the same input updates different experts while only one is finally used, and its second training stage fixes the routing strategy to address it.

```quote
We find that the last fluctuation step of 40.9% tokens exceeds 20%, which means 40.9% tokens do not have a stable target expert when 20% of all training steps have been done.
Furthermore, 29.1% tokens still change their target experts after half of the whole training process, and 15.4% tokens even change the target expert after 80% of all training steps, which is nearing the training ending.
These statistics prove that the routing fluctuation problem indeed exists in previous MoE methods.
```

## Method

The source tracks, for every token of the BASE Layer validation set over the whole training process, the step at which the token's target expert last differs from its target expert at the final step, and plots the cumulative token percentage against that step as a fraction of all training steps (Figure 2 of the source).

## Remarks

- The statistics are for BASE Layer on the source's validation set; the source does not measure them for every routing rule, and its claim that the problem exists "in previous MoE methods" is an inference from this one architecture.
- The claim that fluctuation harms sample efficiency is argued, not measured directly: the source measures the perplexity gain of its fixed routing strategy, not the cost of the fluctuation itself.
- The observation is about training dynamics; it says nothing about what the trained model can represent.