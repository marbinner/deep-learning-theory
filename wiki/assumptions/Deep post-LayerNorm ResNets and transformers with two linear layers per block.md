---
type: assumption
summary: The architecture is a post-LayerNorm ResNet with two linear layers per block or a post-LayerNorm transformer with two linear layers in its MLP sub-block and one or two in its attention sub-block.
axis: architecture
source: "[[sukenik2025neural]]"
locator: "Definitions 3.1 and 3.2"
review: draft
---

The architecture is either an $L$-block residual network with LayerNorm and two linear layers per block (an $L$-RN2) or an $L$-block transformer with two linear layers in its MLP sub-block and one or two linear layers in its attention sub-block (an $L$-T12 or an $L$-T22, which the source groups as `L-Tx2` for x equal to one or two). The activation is the ReLU function, and LayerNorm is applied between residual connections (post-LN).

```quote
An $L$-block ResNet with LayerNorm and one linear layer per block (later referred to as $L$-RN1) is defined as

$$f_{\theta}=\mathop{\rm lin}\nolimits_{L}\circ\mathop{\rm LN}\nolimits\circ(\mathop{\rm id}\nolimits+\,\sigma\circ\mathop{\rm lin}\nolimits_{L-1})\circ\mathop{\rm LN}\nolimits\circ(\mathop{\rm id}\nolimits+\sigma\circ\mathop{\rm lin}\nolimits_{L-2})\circ\dots\circ\mathop{\rm LN}\nolimits\circ(\mathop{\rm id}\nolimits+\sigma\circ\mathop{\rm lin}\nolimits_{1})\circ\mathop{\rm LN}\nolimits\circ\mathop{\rm lin}\nolimits_{0},$$

(1)

[...]

Analogously, $L$-RN2 denotes a ResNet with two linear layers per block defined as

$$f_{\theta}=\mathop{\rm lin}\nolimits_{L}\circ\mathop{\rm LN}\nolimits\circ(\mathop{\rm id}\nolimits+\mathop{\rm lin}\nolimits_{L-1,2}\circ\sigma\circ\mathop{\rm lin}\nolimits_{L-1,1})\circ\dots\circ\mathop{\rm LN}\nolimits\circ(\mathop{\rm id}\nolimits+\mathop{\rm lin}\nolimits_{1,2}\circ\sigma\circ\mathop{\rm lin}\nolimits_{1,1})\circ\mathop{\rm LN}\nolimits\circ\mathop{\rm lin}\nolimits_{0},$$

(2)

[...]

An $L$-block transformer with one or two linear layers in the attention sub-block and one or two layers in the MLP sub-block (later referred to as $L$-T11, $L$-T12, $L$-T21, $L$-T22 based on the number of linear layers in attention and MLP sub-blocks, respectively) is defined as
```


## Remarks

- The source's definitions are the post-LayerNorm versions, where LayerNorm acts between residual connections; the source states that its results do not qualitatively change for pre-norm versions.
- The residual networks in the source are stacks of dense linear layers and ReLU nonlinearities with LayerNorm and residual connections; the transformers are single-head attention models with the masking matrix of Definition 3.2.
