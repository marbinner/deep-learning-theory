---
type: definition
kind: property
summary: Localization-informed editing is the property that the layer at which causal tracing finds a fact is also the layer at which editing that fact succeeds best.
source: "[[hase2023does]]"
locator: "Section 1"
review: draft
---

**Localization-informed editing** is the property of a model-editing method that its success at changing a fact follows the localization of that fact: the layer at which [[causal tracing]] finds the strongest effect on the fact is the layer at which an edit of the fact succeeds best, so that one should choose the edit layer by first localizing the fact. The property is about the relation between two measurements on the same fact, not about whether the fact is localized.

```quote
The connection between localization (identifying components of a model responsible for a certain behavior) and editing (changing model components in order to change model behavior) is predicated on the reasonable assumption that one should go about editing a model by first localizing a behavior to a specific component and then choosing to edit that particular component.
```

## Remarks

The source finds that the property does not hold for ROME on [[GPT-J-6B|GPT-J]]: the tracing effect explains 0.1% of the variance in rewrite score once the edit layer is known, while the layer alone explains 94.7% (Table 1). Across ROME, MEMIT and constrained fine-tuning, tracing effects add at most 3.2% of the variance over the edit layer, whose coefficient of determination averages 58.5% (Section 5.3). It says that causal tracing may still answer where information is carried in the forward pass, which is a different question.
