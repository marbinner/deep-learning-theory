---
type: definition
kind: object
axis: architecture
summary: A transcoder whose features are divided into layers, so that each feature reads the residual stream at one layer and writes to the MLP outputs of that layer and every later one.
uses: ["[[Transcoder]]"]
source: "[[Ameisen et al. 2025]]"
locator: "Building an Interpretable Replacement Model, Architecture"
review: draft
---

A **cross-layer transcoder** is a transcoder whose features are divided into layers, as many as the model has: a feature of layer $l$ reads the residual stream at that layer through an encoder, and writes to the reconstruction of the MLP output of every layer from $l$ to the last through a decoder for each. With $x^{(l)}$ the residual stream at layer $l$ and $h^{(l)}$ the output of the MLP there, it computes

$$z^{(l)} = \operatorname{JumpReLU}\bigl(W^{(l)} x^{(l)}\bigr), \qquad \hat h^{(l')} = \sum_{l=1}^{l'} U^{(l \to l')} z^{(l)} ,$$

where $W^{(l)}$ is the encoder at layer $l$ and $U^{(l \to l')}$ the decoder from layer $l$ to layer $l'$. All features of all layers are trained jointly, so the MLP output at a layer is reconstructed by the features of every earlier layer, and a feature that is present in many layers is one feature with a decoder in each of them.

```quote
A cross-layer transcoder (CLT) consists of neurons (“features”) divided into L layers, the same number of layers as the underlying model. The goal of the model is to reconstruct the outputs of the MLPs of the underlying model, using sparsely active features. The features receive input from the model’s residual stream at their associated layer, but are “cross-layer” in the sense that they can provide output to all subsequent layers.
```

> [!notation]
> - $\operatorname{JumpReLU}$ — the nonlinearity of the features of a cross-layer transcoder, which the source names and does not define.
> - $h^{(l)}$ — the output of the MLP of the model at layer $l$, which the cross-layer transcoder reconstructs.

## Remarks

- The source writes `x^{\ell}` for $x^{(l)}$, `y^{\ell}` for $h^{(l)}$, `a^{\ell}` for $z^{(l)}$, `W_{enc}^{\ell}` for $W^{(l)}$ and `W_{dec}^{\ell' \to \ell}` for $U^{(l \to l')}$. Its $L$ is the number of layers, as in this wiki.
- The training loss is the squared reconstruction error of the MLP outputs summed over the layers, plus a sparsity penalty that multiplies each feature's activation by a saturating function of the norm of its decoder vectors. The source reports that the combination of a JumpReLU with this penalty modestly beat alternatives on the trade-off between reconstruction error and the number of active features.
- A cross-layer transcoder is one of the variants the crosscoder source calls strictly causal: each feature reads the residual stream at one layer and predicts the MLP outputs of that layer and the later ones (Section 3.3.2). The same source warns that a strictly causal crosscoder cannot capture the computation performed by attention layers (Section 2.1).
