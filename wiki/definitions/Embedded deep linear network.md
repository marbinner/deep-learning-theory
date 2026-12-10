---
type: definition
kind: object
summary: A deep linear network sandwiched between two frozen invertible matrices, whose input and output spaces can differ by an arbitrary invertible transformation of a shared underlying signal.
axis: architecture
source: "[[ziyin2025proof]]"
locator: "Section 2, Model"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

An **embedded deep linear network** (EDLN) computes, on an input $x$,

$$f(x) = M_{\mathrm{out}} \, W^{(D)} W^{(D-1)} \cdots W^{(1)} \, M_{\mathrm{in}} \, x ,$$

where $W^{(1)}, \dots, W^{(D)}$ are the trainable weight matrices of a [[Deep linear network (definition)|deep linear network]], $D$ is the number of them, and $M_{\mathrm{in}}$ and $M_{\mathrm{out}}$ are arbitrary invertible matrices, frozen during training, that stand for the layers before and after the block under study. The $i$-th layer computes its representation by the product of the first $i$ weight matrices with $M_{\mathrm{in}} x$. The **width** of the model is the smallest row dimension of the trainable weight matrices.

Two EDLNs are trained on different *views* of one dataset ([[One dataset seen through two invertible transforms]]). One network is trained on the pairs $(Z_{\mathrm{A}} x_i, y_i)$ and the other on $(Z_{\mathrm{B}} x_i, y_i)$, where $Z_{\mathrm{A}}$ and $Z_{\mathrm{B}}$ are arbitrary invertible matrices and the $y_i$ are the same labels. The matrices $Z_{\mathrm{A}}$ and $Z_{\mathrm{B}}$ model different modalities or encodings of the same underlying data.

```quote
The model we study is what we call an embedded deep linear network, whose output for input $x$ is given by [...] where $W_{i}$ is the trainable weight matrix of the $i$-th layer, and $M^{O}$ and $M^{I}$ are arbitrary invertible matrices and are frozen during training. [...] The width of this model is defined as the smallest row dimension of all the weight matrices. [...] Now, we will train two networks (with potentially different depths and widths) on different “views” of the same data, which can be seen as a mathematical abstraction of the multimodal experimental setting of Ref. Huh et al. (2024).
```

> [!notation]
> - $M_{\mathrm{in}}$ — the frozen invertible matrix at the input of the embedded block, modeling the layers before it.
> - $M_{\mathrm{out}}$ — the frozen invertible matrix at the output of the embedded block, modeling the layers after it.
> - $D$ — the number of trainable weight matrices of the embedded network: its depth.

## Remarks

- The source writes the trainable factors as `W_{1}, ..., W_{D}`, counting from the input; this wiki's layer index runs the other way, so this note writes them as $W^{(1)}, \dots, W^{(D)}$ and the depth as $D$ to keep $L$ free for the depth of other networks.
- The requirement the source puts on the width is that it be no smaller than the rank of the target map, so that the global minimum exists ([[ziyin2025proof]], Theorem 1).
- The model is a linear function of the input; the source presents it as a model of the learning dynamics and the loss landscape of a nonlinear network, citing the deep linear network literature, and not as a model of expressivity (Section 2).
- The definition is the setting of the theorem proved in [[ziyin2025proof]]: every pair of layers of two such networks trained by stochastic gradient descent on views of one dataset is perfectly aligned.