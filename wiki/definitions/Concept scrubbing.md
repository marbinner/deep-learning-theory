---
type: definition
kind: procedure
summary: Erasing linearly available concept information from every layer of a network by fitting least-squares concept erasure sequentially from the first layer to the last.
axis: algorithm
source: "[[belrose2023leace]]"
locator: "Section 6, Algorithm 1"
review: draft
---

**Concept scrubbing** applies [[Least-squares concept erasure]] to the hidden states of every layer of a network. It fits the erasure map for the first layer on the inputs and concept labels, scrubs that layer's hidden states, feeds the scrubbed states to the next layer, and repeats sequentially to the last layer, rather than fitting all layers independently on the unscrubbed model.

```quote
Instead, we would like to erase all linear information about a concept in the activations at every layer, which we term concept scrubbing. [...] Instead, we fit LEACE parameters sequentially, starting from the first layer and proceeding to the final layer. After we compute $(\mathbf{P},\mathbf{b})$ for a layer, we immediately use them to scrub the hidden states for that layer, then feed these scrubbed embeddings to the next layer (Algorithm 1).
```

## Remarks

- The source says the sequential order is needed because an intervention at a layer changes the distribution of hidden states at all later layers, so independently fitted maps for all layers may fail to erase the concept (Section 6).
- The source reports that concept scrubbing with LEACE caused the norm of the embedding to diverge at some layers in early experiments; Appendix H adds a convex combination with an orthogonal projection when the trace of the covariance would increase.
