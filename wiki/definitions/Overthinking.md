---
type: definition
kind: property
summary: The property of a language model on a prompt of incorrect few-shot demonstrations that its prediction is more accurate when read from an intermediate layer than from the final layer.
source: "[[halawi2023overthinking]]"
locator: "Abstract and Section 4"
review: draft
---

A pretrained language model **overthinks** on a prompt of incorrect few-shot demonstrations when its prediction for the query is more accurate read from an intermediate layer of the residual stream than from the final layer. The early layers give about the accuracy they give under correct demonstrations; after a critical layer the accuracy under incorrect demonstrations falls, so that the later layers cost accuracy rather than add it, and stopping early raises the accuracy.

```quote
We study harmful imitation through the lens of a model’s internal representations, and identify two related phenomena: overthinking and false induction heads. The first phenomenon, overthinking, appears when we decode predictions from intermediate layers, given correct vs. incorrect few-shot demonstrations. At early layers, both demonstrations induce similar model behavior, but the behavior diverges sharply at some “critical layer”, after which the accuracy given incorrect demonstrations progressively decreases.
```

## Remarks

- The source calls the layer at which the two behaviours diverge the **critical layer**, and finds that it is the same across almost all of the datasets of a model, though it differs between models.
- Overthinking is a property of the prediction read from a layer, and the layer at which it is measured is fixed by a rule: the source reports the layer at which the accuracy gap first reaches half its final value.
- The property is stated for the [[Logit lens|logit lens]] in the source, which trains nothing; the later layers are then not removed from the model but skipped in the read-out, and the source also removes them and ablates late attention heads, with a similar effect.
