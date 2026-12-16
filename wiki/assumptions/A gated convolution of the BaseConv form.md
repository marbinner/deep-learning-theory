---
type: assumption
summary: "The sequence model is a BaseConv layer: one elementwise product of a linear projection of the tokens with a convolution of them, with the filters of the convolution fixed and not read from the tokens."
axis: architecture
architectures: ["[[Convolutional networks]]"]
source: "[[arora2023zoology]]"
locator: "Definition 4.1"
review: draft
---

The sequence model is a [[Convolutional networks|convolutional]] gated model of the BaseConv form of [[arora2023zoology]], Definition 4.1: every layer applies one elementwise product of a linear projection of the tokens with a convolution of them, and the filters of the convolution are learnable parameters of the layer that do not depend on the tokens. There is no attention and no recurrence, and the memory of the past is the window of the convolution, which grows with the length of the sequence.

```quote
Given an input $\bm{u}\in\mathbbm{R}^{N\times d}$, the BaseConv operator for layer $\ell$ is defined as:
[...]
where the layer is parameterized by learnable filters $\bm{h}\in\mathbbm{R}^{N\times d}$, a linear projection $\bm{W}^{\ell}\in\mathbbm{R}^{d\times d}$,
and 'bias' matrices $\bm{b}_{1},\bm{b}_{2}\in\mathbbm{R}^{N\times d}$. The $\odot$ is component-wise product and convolution of two matrices is computed as convolution of the corresponding columns.
```

## Remarks

- The condition is on the form of one layer and on the filters being fixed. The source's Theorem 4.5 drops the second half — filters read from the tokens — and buys a constant number of layers with it; the condition here is the one Theorem 4.4 holds under.
- It is a stronger condition than the [[Non-gated state space model]] of [[merrill2024illusion]], which is about the transition of a recurrence, and it says nothing of a state: a BaseConv layer keeps no fixed-size state, and its memory of the past is the window of its convolution.