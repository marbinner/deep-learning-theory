---
type: definition
kind: property
summary: "The residual stream of a model carries the observer's belief over the hidden states of the process that generated its training data, so that a linear map of the activations recovers the geometry of the belief simplex."
source: "[[shai2024belief]]"
locator: "Sections 2.3 and 3.1"
review: draft
---

A model's residual stream **represents the belief state geometry** of its training data when there is a linear map of its activations onto the belief simplex of the ground-truth [[Edge-emitting hidden Markov model|edge-emitting hidden Markov model]] that reproduces the [[Belief state|belief state]] of each input sequence: the map sends the activations of a sequence close to the point of the simplex that the tokens of the sequence induce, and the geometry of the map's image matches the fractal geometry of the simplex over the hidden states. The property is about the presence of the belief state in the activations, not about the model using it in its computation: a model can represent the belief state without computing the [[Mixed-state presentation]]'s update rule, and a probe cannot tell the two apart. The source tests the property by an affine regression from the residual stream to the exact belief states, and reads the mean squared error of the fit and the geometry of its image ([[shai2024belief]], Section 2.3, Appendix A.5); the $R^2$ values it reports are of the correlations of pairwise distances, in Section 3.2.

```quote
These results provide compelling evidence for our central claim: transformers trained on data with hidden generative structure will learn to represent the geometry of belief states in their residual stream.
```

## Remarks

- The property is about one layer's residual stream, or about the concatenation of all of them; the source measures both and they need not agree ([[shai2024belief]], Section 3.3).
- The belief state is more than the next-token distribution: a model can represent it while its next-token predictions are unchanged ([[shai2024belief]], Section 3.2).
- The property is what the [[Linear probes|probing]] literature calls a linear readout with a known target; what it does and does not show about the model's computation is the question of [[Linear probes]].