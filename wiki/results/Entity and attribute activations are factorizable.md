---
type: result
summary: "In LLaMA-30b on the capitals binding task, swapping an entity or attribute activation for that of another context swaps which attribute the model binds to the entity."
rigor: empirical
provenance: published
source: "[[feng2024binding]]"
locator: "Section 3.1, Factorizability of activations"
about: ["[[Entity binding]]"]
assumes: ["[[Binding task]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

On the capitals instance of a [[Binding task]] with two entity-attribute pairs, [[feng2024binding]] run causal mediation on LLaMA-30b: they take the activations of a target context and replace the activation of one entity token, or of one attribute token, by the corresponding activation from a source context, holding the other activations fixed. Replacing the attribute activation of pair $k$ makes the model place high probability on the new attribute when queried with the entity of pair $k$, and leaves the other pair's answer unchanged. Replacing the entity activation makes the model answer about the new entity, and replacing both makes it answer for the new pair. The source reports this as support for factorizable activations, a prediction of the [[Binding ID mechanism]].

```quote
The first property of $Z_{\text{context}}$ we test is factorizability. In our claimed mechanism, information is highly localized—$Z_{A_{k}}$ contains all relevant information about $A_{k}$, and likewise for $Z_{E_{k}}$. [...] Results are shown in Fig. 3 and support the factorizability hypothesis. As an example, consider Fig. 3(a). In the None setting (no intervention), we see high log probs for $A_{0}$ when queried for $E_{0}$, and for $A_{1}$ when queried for $E_{1}$. This indicates that the LM is able to solve this task. Next, consider the Attribute intervention setting ($A_{0}\to A_{0}^{\prime}$): querying for $E_{0}$ now gives high log probs for $A_{0}^{\prime}$, and querying for $E_{1}$ gives $A_{1}$ as usual. Finally, in the Both setting (where both entity and attribute are swapped), querying $E_{0}^{\prime}$ returns $A_{0}^{\prime}$ while querying $E_{0}$ leads to approximately uniform predictions.
```

## Method

The source swaps activation slices from a source context into a target context and measures the mean log probabilities the model assigns to the candidate attributes for each query entity, over 100 sampled contexts; the reported accuracy is the median-calibrated accuracy. The activations of an entity token include the token immediately after the entity token, because the paper finds that both encode the entity binding information (Section 3.1, Experiment details). The experiment is run on LLaMA-30b; the paper reports the same test for the other binding tasks in Appendix J.

## Remarks

The result is an observation from causal interventions, not a proof that every transformer represents binding this way. It reports factorizability of the activations at the entity and attribute token positions; the paper's argument that factorizability together with position independence implies the binding ID mechanism is an informal argument in Appendix B.
