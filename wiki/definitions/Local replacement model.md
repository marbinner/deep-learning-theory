---
type: definition
kind: object
summary: The model of one prompt in which a cross-layer transcoder stands in for the MLPs, the attention patterns and normalization denominators of that prompt are frozen, and the reconstruction error is added back.
uses: ["[[Cross-layer transcoder]]"]
source: "[[Ameisen et al. 2025]]"
locator: "The Local Replacement Model"
review: draft
---

A **local replacement model** of a prompt is the model that results from three changes to the underlying model on that prompt: the [[Cross-layer transcoder]] stands in for the MLP layers, the attention patterns and normalization denominators are those of the underlying model's forward pass on the prompt, and an error adjustment is added to the transcoder's output at each pair of token position and layer, equal to the difference between the true MLP output on the prompt and the transcoder's output. With these three changes every activation and logit of the local replacement model equals that of the underlying model, and the model can be read as a fully connected network over the token positions whose neurons are the transcoder features active there. Its only nonlinearities are those applied to feature preactivations.

```quote
While running the replacement model can sometimes reproduce the same outputs as the underlying model, there is still a significant gap, and reconstruction errors can compound across layers. [...] To that end, when studying a fixed prompt p, we construct a local replacement model, which [...] Substitutes the CLT for the MLP layers (as in the replacement model); [...] Uses the attention patterns and normalization denominators from the underlying model's forward pass on p [...] Adds an error adjustment to the CLT output at each (token position, layer) pair equal to the difference between the true MLP output on p and the CLT output on p [...]
```

## Remarks

- The local replacement model agrees with the underlying model on the prompt by construction, but that agreement does not show that the two use the same mechanism: the source measures the difference by perturbing both and comparing their responses, which it calls mechanistic faithfulness.
- The attention patterns are frozen, so the model contains the effect of attention through its output-value circuits and says nothing about how the patterns are computed by the query-key circuits.
- The source compares the local replacement model to a Taylor approximation at a point: the two agree near the point and diverge away from it.
