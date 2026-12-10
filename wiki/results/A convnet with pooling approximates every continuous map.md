---
type: result
kind: theorem
summary: A convnet with downsampling approximates every continuous map of signals to a number, with no condition on the map beyond continuity.
rigor: proved
provenance: published
source: "[[yarotsky2022universal]]"
locator: "Theorem 3.2"
assumes: ["[[Signal on a grid and its translation]]"]
independent-of: [target, initialization, objective, algorithm, regime]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $\Xi$ be a signal on $\mathbb{R}^\nu$ with $c_{\mathrm{in}}$ channels, in the sense of [[Signal on a grid and its translation]], and let $\mathrm{target}$ be a map from such signals to the real numbers that is continuous in the norm topology. Then $\mathrm{target}$ is a limit point of [[Convolutional network (definition)|convnets with downsampling]] — convolutions on a grid subsampled by a fixed stride at every layer — if and only if $\mathrm{target}$ is continuous. No symmetry of the target is assumed and none is needed.

```quote
A map $f:V\to\mathbb{R}$ is a limit point of convnets with downsampling if and only if $f$ is continuous in the norm topology.
```

> [!notation]
> - $c_{\mathrm{in}}$ — the number of channels of the input signal of a convnet: the $c$ of [[Convolutional network (definition)]] at its first layer.
> - $\mathrm{L}^2$ — the space of square-integrable signals of [[Signal on a grid and its translation]], with its norm topology.
> - $\mathrm{target}$ — the target function: the map from a signal to its output.
> - $\varepsilon$ — the accuracy that the approximating convnet reaches on a compact set of signals.
> - $a$ — the spacing of the grid on which the convnet's layers act; the limit takes it to zero.
> - $\mathrm{stride}$ — the factor by which each pooling layer subsamples the grid; it is fixed and the same at every layer.

## Proof

In the source, Section 3.3, which sketches the proof as completely analogous to and simpler than that of Theorem 3.1. Necessity: a limit point of continuous maps is continuous. Sufficiency: the stride is bounded by the size of the receptive field, Eq. (3.29) of the source, so every point of the input domain is connected by the architecture to the output, the copy construction of Lemma 3.1 goes through, and the target is approximated on a compact set by first restricting it to the finite grid the network sees.

## Remarks

- The theorem is the complement of [[A convnet without pooling approximates a map if and only if the map is translation equivariant]]: pooling removes the restriction on the target, because it erodes the translation equivariance of the layers. The source says that it therefore does not assume the maps it approximates to be translation invariant (Section 3.3).
- "Limit point" is the source's Definition 3.4, the same continuum limit as for Theorem 3.1: the grid spacing goes to zero and the spatial range grows without bound, with the stride and the receptive field fixed. It says nothing about a finite network trained on a finite sample, and nothing about how many samples a target needs.
- The output is a single number, not a signal: the source considers maps from signals to the reals, and its stride must not exceed the size of the receptive field, Eq. (3.29) of the source, so that information from every node of the grid reaches the next layer.
- The source's symbols are `s` for the stride, `$\lambda$` for the spacing, `$\Lambda$` for the range and `$L_{\mathrm{rf}}$` for the receptive field; this wiki reads the stride as $\mathrm{stride}$ and the spacing as $a$, since `s`, `L` and `$\lambda$` are taken elsewhere.