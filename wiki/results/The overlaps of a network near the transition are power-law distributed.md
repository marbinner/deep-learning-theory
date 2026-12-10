---
type: result
summary: Near the transition the distribution of positive overlaps and of negative overlaps of a fully connected network follow power laws with exponents that depend on the activation function.
rigor: empirical
provenance: published
source: "[[geiger2019jamming]]"
locator: "Section VI, Figure 8"
assumes: ["[[Hinge loss]]", "[[Inputs uniform on the sphere]]", "[[Exact minimizer of the training objective]]"]
unreported: [target]
shows: []
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the training inputs be [[Inputs uniform on the sphere|uniform on the sphere]] of radius $\sqrt d$, the labels random $\pm 1$, and the fitted weights an [[Exact minimizer of the training objective|exact minimizer]] of the [[Hinge loss]] of a fully connected network near the transition. Let $\Delta$ be the overlap of a training example. **For rectified linear units, the distribution of positive overlaps follows the power law $P_+(\Delta/\sqrt{\mathcal{L}}) \sim (\Delta/\sqrt{\mathcal{L}})^{\vartheta}$ with $\vartheta \approx 0.3$, and the distribution of negative overlaps follows $P_-(\Delta) \sim |\Delta|^{-\gamma}$ with $\gamma \approx 0.2$, over about two decades; for hyperbolic tangent activations the exponents are $\vartheta \approx 0.2$ and $\gamma \approx 0.16$.** The exponents appear to differ from those of the jamming of particles.

```quote
Remarkably, they behave as power laws for about two decades, $P_{+}(\Delta/\sqrt{\cal L})\sim(\Delta/\sqrt{\cal L})^{\theta}$ and $P_{-}(\Delta)\sim|\Delta|^{-\gamma}$, with novel exponents $\theta\approx 0.3$ and $\gamma\approx 0.2$ that appear to differ from those found for the jamming of particles (which are $\theta\approx 0.42311\ldots$ and $\gamma\approx 0.41269\ldots$ ). For comparison, in Fig. 8 (c,d) we show the distribution of the same variables for tanh-networks, that also display power-law behaviors but with different exponents $\theta\approx 0.2$ and $\gamma\approx 0.16$.
```

> [!notation]
> - $\Delta$ — the overlap of one training example, $\varepsilon$ minus the label times the output.
> - $\vartheta$ — the exponent of the power law of the distribution of positive overlaps.
> - $\gamma$ — the exponent of the power law of the gap distribution.
> - $P_+$ — the distribution of positive overlaps, rescaled by the square root of the loss.
> - $P_-$ — the distribution of negative overlaps, the gaps.

## Method

The source measures the two distributions near threshold for depths $L = 2, 3, 5$, rescaling the positive overlaps by the square root of the loss, and fits power laws over about two decades.

## Remarks

The source reads the power laws as a sign that the network is marginally stable and that the learning dynamics may occur by avalanches, where the unsatisfied constraints change by bursts, as in packings of particles. There is no theory yet that explains the exponents for deep networks.
