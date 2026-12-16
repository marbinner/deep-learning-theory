---
type: assumption
summary: Each sublayer reads every token through a layer-norm of a masked residual stream and adds its output back to the residual stream.
axis: architecture
source: "[[merrill2025little]]"
locator: "Section 2, Transformer Sublayers"
architectures: ["[[Transformers]]"]
review: draft
---

In every layer and sublayer, the input to self-attention or to the feedforward network is the layer-normalized residual stream after elementwise multiplication by a learned mask vector, which can select a subset of residual-stream coordinates. The sublayer's output is then added to the unnormalized residual stream. The layer-norm may be standard layer-norm or RMS norm, and the residual stream is initialized to the token embedding plus the positional encoding.

```quote
Masked pre-norm: We assume standard pre-norm (Xiong et al., 2020) but add a learned mask vector $\mathbf{m}\in\mathbb{R}^{m}$ that can select specific dimensions of the residual stream per sublayer.
Under masked pre-norm, the sublayer input will be read as sequence of normalized residual stream values $\mathbf{z}_{i}=\mathsf{layer\_norm}(\mathbf{m}\odot\mathbf{h}_{i})$,
where $\odot$ is elementwise product and
layer-norm can be standard layer-norm (Ba et al., 2016) or RMS norm (Zhang and Sennrich, 2019).
The sublayer then maps $\mathbf{z}_{1},\ldots,\mathbf{z}_{n}$ to a sequence $\delta_{1},\ldots,\delta_{n}$, and updates the residual stream as $\mathbf{h}^{\prime}_{i}=\mathbf{h}_{i}+\delta_{i}$.
```

## Remarks

- The mask lets a layer read selected coordinates from the residual stream without interference from other coordinates, which the source uses for memory management in its constructions (Sections 2 and 2.1).
- This is the source's deviation from the standard pre-norm transformer, alongside averaging-hard attention ([[Saturated transformer (definition)]]) (Section 2).
