---
type: assumption
axis: architecture
summary: "The first attention layer has a single attention head, or two heads where the Mess3 parameters require them, so the layer can implement the constrained belief update of the spectral theory."
source: "[[piotrowski2025constrained]]"
locator: "Appendix B"
architectures: ["[[Transformers]]"]
review: draft
---

The first layer's attention is a single head, or two heads where the Mess3 parameters require them: the source's experiments use either a single-head or a double-head attention mechanism depending on the Mess3 parameters, and its systematic evaluation finds a single layer with two attention heads sufficient across the parameter settings. The source makes the ansatz of Section 4.4 that the role of attention in the first layer is to implement the constrained belief update of Eq. (5), whose geometric embedding is Eq. (6), via the spectral mechanism of Eq. (7); the footnote to that ansatz says the details of the correspondence break down if there are many attention heads in the first layer. What the layer then computes under this setting is the subject of a measurement the source reports in Section 4.4.1 and Appendix F, not of this condition.

```quote
Depending on the Mess3 parameters, we use either a single-head or a double-head attention mechanism.
```

## Remarks

- The condition is the architectural counterpart of the ansatz of Section 4.4: the source makes the ansatz that the role of attention in the first layer is to implement the constrained belief update via the spectral mechanism of Eq. (7), and the footnote to that ansatz says the details of the correspondence break down if there are many attention heads in the first layer.
- A statement under this condition holds for the two-head configuration as well as the one-head one: the condition is that the layer can implement the update, not how many heads it takes.
- The oscillation condition itself — when a second head is required — is what the source observes, in Section 4.4.1 and Appendix F, and is stated there as a finding, not as a setting.