---
type: result
summary: "On LLaMA-13b with two entity-attribute pairs, linear combinations of binding vectors remain valid binding IDs, with nearby vectors confused and distant ones distinguished."
rigor: empirical
provenance: published
source: "[[feng2024binding]]"
locator: "Section 4.2, The Geometry of Binding ID Vectors, Figure 5"
shows: ["[[Binding subspace]]"]
about: ["[[Entity binding]]"]
assumes: ["[[Binding task]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

On LLaMA-13b with two entity-attribute pairs of a [[Binding task]], [[feng2024binding]] erase the binding information of the second pair by subtracting its binding difference vector, which reduces accuracy to chance, and then add candidate binding vectors formed as linear combinations of the two basis difference vectors from a three-pair context. When the candidate vector of the second pair is close to that of the first, the model is confused and accuracy is near 50%; when they are far apart, accuracy is consistently high, including for combinations with negative coefficients. The paper reads this as valid binding vectors occupying a continuous [[Binding subspace]] with a metric under which nearby IDs are hard to tell apart.

```quote
We next investigate the geometric structure of valid binding vectors and find that linear interpolations or extrapolations of binding vectors are often also valid binding vectors. This suggests that binding vectors occupy a continuous binding subspace. We find evidence of a metric structure in this space, such that nearby binding vectors are hard for the model to distinguish, but far-away vectors can be reliably distinguished and thus used for the binding task. [...] When $v_{1}$ is close to $v_{0}$, the LM gets close to 50% accuracy, which indicates confusion. Far away from $v_{1}$, the network consistently achieves high accuracy, demonstrating that linear combinations of binding IDs (even with negative coefficients) are themselves valid binding IDs.
```

## Method

The source obtains two basis difference vectors by averaging over a three-pair context, fixes one candidate binding vector at a point in their two-dimensional span, varies the other over the grid, and records the mean median-calibrated accuracy of LLaMA-13b. The full grid and the procedure for adding vectors to the erased binding are in Appendix G; the main text states that the paper uses LLaMA-13b for computational reasons.

## Remarks

The subspace and metric are empirical properties of the measured activations; the source says the geometry hints at attention heads that compare binding ID vectors through a quadratic form but calls that a speculation. The policy paper does not identify which attention heads, if any, perform the comparison.
