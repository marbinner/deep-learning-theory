---
type: definition
kind: property
summary: Localized factual recall is the property that a factual association is recalled by a small set of middle-layer MLP computations at the last token of the subject, whose output is then carried to the prediction by attention.
source: "[[meng2022locating]]"
locator: "Section 2.3"
review: draft
---

**Localized factual recall** is the property of a transformer language model that the recall of a [[factual association]] runs through a small set of middle-layer MLP computations at the last token of the subject: each such MLP accepts an input that encodes the subject and produces an output that recalls a memorized property of it, and attention at higher layers copies the summed output to the final token. It says that the computation is localized in the MLP modules, at middle layers, and at the subject's last token; it does not say that a fact is stored in one MLP layer only.

```quote
Based on causal traces, we posit a specific mechanism for storage of factual associations: each midlayer MLP module accepts inputs that encode a subject, then produces outputs that recall memorized properties about that subject. Middle layer MLP outputs accumulate information, then the summed information is copied to the last token by attention at high layers.
```

## Remarks

The source calls this the localized factual association hypothesis and conjectures that any fact could be equivalently stored in any one of the middle MLP layers. The property is what the causal traces of [[meng2022locating]] are evidence for; [[hase2023does]] does not deny it, but finds that it does not tell us which layer to edit.
