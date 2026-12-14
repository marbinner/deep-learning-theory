---
type: definition
kind: object
axis: architecture
summary: For an attention-only transformer, the sum at one token position of the token embedding and the outputs of every earlier attention head; a transformer with MLP layers adds each MLP output as well.
source: "[[elhage2021mathematical]]"
locator: "Virtual Weights and the Residual Stream as a Communication Channel"
architectures: ["[[Transformers]]"]
review: draft
---

In the attention-only transformer that the framework studies, the **residual stream** after layer $l$ at one token position is the sum of the token embedding of that position and the outputs of every earlier attention head at the same position:

$$\varrho^{(l)} = \mathcal{E} e + \sum_{l'=1}^{l} \sum_{h \in \mathcal{G}_{l'}} u^{(l')}_{h} .$$

A transformer with MLP layers has, in addition, the output of each MLP layer at the same position. The paper's residual stream is the sum of the output of all the previous layers and the original embedding, and the formula above is that sum when every layer is an attention layer.

The stream itself does no processing. Each layer reads it by a linear map and writes its output by adding a linear map back into it, so the stream is the channel through which every pair of layers communicates. Because the sum is linear, a later layer can be connected directly to an earlier one by a **virtual weight**, the product of the earlier layer's output projection with the later layer's input projection, however many layers lie between them.

```quote
The residual stream is simply the sum of the output of all the previous layers and the original embedding. We generally think of the residual stream as a communication channel, since it doesn't do any processing itself and all layers communicate through it. [...] Every layer performs an arbitrary linear transformation to "read in" information from the residual stream at the start, [...] and performs another arbitrary linear transformation before adding to "write" its output back into the residual stream.
```

> [!notation]
> - $\varrho^{(l)}$ — the residual stream after layer $l$ at one token position: a vector in $\mathbb{R}^{d_{\mathrm{model}}}$.
> - $d_{\mathrm{model}}$ — the dimension of the residual stream.
> - $\mathcal{E}$ — the token embedding matrix: it maps a one-hot token to the residual stream at the first layer.
> - $e$ — the one-hot encoding of the token at the position.
> - $\mathcal{G}_l$ — the set of attention heads in layer $l$.
> - $h$ — an attention head.
> - $u^{(l)}_h$ — the vector that head $h$ of layer $l$ adds to the residual stream at the position.

```figure
id: residual-stream-reads-and-adds
title: Each layer reads the residual stream and adds its output to it
about: A schematic of the residual stream at one token position, after the definition. The stream starts as the token embedding; each layer, here an attention layer and then an MLP layer, reads it by a linear map and adds its output back to it, so that after the last layer the stream is the sum of the embedding and of the outputs of every layer.
frame: 0 .. 12 | 0 .. 5
arrow: (0.3, 1.2) (11.7, 1.2)
text: (1.1, 1.65) | embedding
text: (6.0, 0.45) | the residual stream at one token position
arrow: (2.8, 1.2) (2.8, 2.8) | reads | left
box: (2.3, 2.8) (4.7, 4.0) | attention
arrow: (4.2, 2.8) (4.2, 1.48) | adds | right
circle: (4.2, 1.2) | 0.28 | + | second
arrow: (7.0, 1.2) (7.0, 2.8)
box: (6.5, 2.8) (8.9, 4.0) | MLP
arrow: (8.4, 2.8) (8.4, 1.48)
circle: (8.4, 1.2) | 0.28 | + | second
```

## Remarks

- The definition is the one the framework uses; an attention-only transformer, whose residual blocks contain attention layers and no MLP layers, meets it. The formula above is the sum over attention heads only; a transformer with MLP layers has in addition the output of each MLP layer, which the paper's residual stream includes. The source writes the residual stream after layer $n$ as `x^n`, its dimension as `d_model`, the embedding matrix as `W_E` and an output as `h(x)`; this note writes $\varrho^{(l)}$, $d_{\mathrm{model}}$, $\mathcal{E}$ and $u^{(l)}_h$ because $x$ is the wiki's input, $W$ the weight matrix of a layer and $h(x)$ its notation for the output of a head.
- Layer normalization is not part of the sum. The source folds all of it into adjacent weights except the division by a standard deviation, which it treats as a reweighting of the paths that pass through the layer; the definition above is the stream before that reweighting.
- A model with biases can be written this way by adding a coordinate that is always one and folding the bias into the weights, so the definition does not need a bias term.