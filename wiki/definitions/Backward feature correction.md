---
type: definition
kind: property
aliases: [Backward correction, BFC]
summary: The improvement, during joint training, of a lower layer's features that comes from the higher layers of the same network.
source: "[[allen2020backward]]"
locator: "Section 1"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

**Backward feature correction** is the property of a training run of the variant of SGD of the source, on a target of the source's class, in which the hidden features of a lower layer move closer to the hidden features of the target network at that layer after one or more higher layers have begun to fit the part of the target that the lower layer alone cannot represent. In the account of [[allen2020backward]], the lower layer first over-fits to components of the target above its own degree; once the higher layers fit those components, their contribution is subtracted from the training objective, and the lower layer is corrected towards the target's lower-level features up to a unitary transformation. The source states the phenomenon for training all the layers together with its simple variants of SGD (Section 1); [[Backward feature correction brings lower-layer features close to the target network's|its theorem]] states it only in the setting of its main theorem, during the training process.

```quote
On the conceptual level, we show (both theoretically and empirically) although lower-level layers in a neural network indeed tend to over-fit to higher complexity signals at the beginning of training, when training all the layers together— using simple variants of SGD— the presence of higher-level layers can eventually help reduce this type of over-fitting in lower-level layers. [...] The backward feature correction step, where a lower-level layer can learn to further improve its feature quality with the help of the learned features in higher-level layers.
```

## Remarks

- The source defines the term by contrast with *forward feature learning*, the step in which a higher layer fits its features from combinations of the lower layers' features. The two steps occur together when all layers are trained at once, which is the setting of every statement that uses this definition.
- The source calls the correction *local* when the lower layer's features change by an amount that vanishes as the information gap grows; that is the case its theory covers, and its experiments measure a correlation above 0.9 between the layer weights before and after the correction.
- The property is about the features that training produces, not about every network with a small training error: the source's Remark 3.2 says that a network which fits the target need not have features close to the target's.
