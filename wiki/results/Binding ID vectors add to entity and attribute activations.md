---
type: result
summary: "On LLaMA-30b with two entity-attribute pairs, adding a binding difference vector to entity or attribute activations reverses the binding, doing both cancels, and random vectors do nothing."
rigor: empirical
provenance: published
source: "[[feng2024binding]]"
locator: "Section 4.1, Mean interventions and Experiments, Table 1"
about: ["[[Entity binding]]"]
assumes: ["[[Binding task]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

On the capitals instance of a [[Binding task]] with two entity-attribute pairs, the binding functions of the [[Binding ID mechanism]] are additive: the paper writes each as the sum of a vector for the entity or attribute and a vector for the binding ID, and estimates the difference between the binding vectors of the two pairs by averaging across contexts. On LLaMA-30b, using 500 samples to estimate the difference, adding that attribute difference to the attribute activations or adding the entity difference to the entity activations reverses the binding, so accuracy under the original belief falls below 3% from above 99% in the control. Applying both interventions cancels and restores accuracy above 97%, and random vectors of the same magnitude in random directions leave the binding unchanged.

```quote
Additivity predicts that performing either mean intervention will reverse the model behavior: $E_{0}$ will be associated with $A_{1}$, and $E_{1}$ with $A_{0}$. Experiments. In our experiments, we fix $n=2$ and use 500 samples to estimate $\Delta_{E}(1)$ and $\Delta_{A}(1)$. We then perform four tests, and evaluate the model accuracy under the original belief. The Control test has no interventions, and the accuracy reflects model’s base performance. The Attribute and Entity tests perform the attribute and entity mean interventions, which should lead to a complete switch in model beliefs so that the accuracy is near 0. Table 1 shows agreement with additivity: the accuracies are above $99\%$ for Control, and below $3\%$ for Attribute and Entity. As a further check, we perform both attribute and entity mean interventions simultaneously, which should cancel out and thus restore accuracy. Indeed, Table 1 shows that accuracy for Both is above $97\%$. Finally, to show that the specific directions obtained by the difference vectors matter, we sample random vectors with the same magnitude but random directions, and perform the same mean interventions with the random vectors. These random vectors have no effect on the model behavior.
```

## Method

The source estimates the difference vector between the binding IDs of pair 1 and pair 0 by averaging the difference of attribute activations, and likewise for entity activations, over 500 sampled contexts. It then adds or subtracts that difference at the two pairs' token positions in a two-pair capitals context and measures median-calibrated accuracy under the original belief. The same intervention is also tested on a one-hop reasoning version in Appendix H and with three-term binding in Appendix I.

## Remarks

The result supports the additive form of the binding functions on LLaMA-30b for two pairs; it does not prove that every binding task uses additive binding vectors. The paper studies the same additivity through cyclic shifts on three pairs in Appendix F.
