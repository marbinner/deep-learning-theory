---
type: result
summary: Pruning the super weight of a language model reduces the magnitude of the massive activation in its channel by 75%, which the paper reads as the weight creating the activation.
rigor: empirical
provenance: published
source: "[[yu2024super]]"
locator: "Section 3.1 and Figure 4"
assumes: ["[[Natural text input to a language model]]", "[[Next-token prediction on text]]"]
unreported: [initialization, objective, algorithm]
uses: ["[[Super weight]]"]
explains: ["[[Massive activations]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In Llama-7B, the [[massive activation]] first appears in the same feature channel as the [[super weight]] and immediately after the layer that holds it. Setting the super weight to zero reduces the magnitude of that activation by 75%, and the paper reads this as the super weight creating the massive activation rather than merely correlating with it. The activation persists through the remaining layers at the same magnitude and position, which the paper attributes to the skip connections.

```quote
To confirm whether this is correlation or causation, we prune the super weight and check the massive activation’s magnitude. Per Figure 4, we discover that pruning the super weight drastically reduces the massive activation’s magnitude. This suggests that the massive activations are created by super weights.
```

## Method

The paper removes the super weight by setting its entry of the down-projection matrix to zero, runs the model, and compares the magnitude of the activation in the same channel with the unmodified model, layer by layer. Figure 4 shows the maximum activation magnitude of the channel across the layers of Llama-7B with and without the super weight.

## Remarks

- The paper's wording is that the measurement suggests the causal reading, and it also reports that restoring the activation recovers only part of the lost quality, so the super weight has effects that are not through this activation (Section 3.2).
- The paper finds the super weight before the down projection is a large product of a gate and up-projection activation, which the super weight then amplifies (Section 3.1).
