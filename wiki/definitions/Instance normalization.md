---
type: definition
kind: object
family: normalization
aliases: [Contrast normalization]
summary: "A layer that standardizes each channel of each example over the spatial positions of that channel alone, subtracting their mean and dividing by their standard deviation."
axis: architecture
source: "[[ulyanov2016instance]]"
locator: "Section 2, Eq. (3)"
normalizes-over: instance
centres: true
learned-scale:
learned-shift:
batch-statistics: false
review: draft
---

**Instance normalization** is a normalization layer that standardizes each channel of each example over the spatial positions of that channel alone, subtracting their mean and dividing by their standard deviation, so that what it computes for one example never involves the other examples of the batch. Let $a \in \mathbb{R}^{B \times C \times P}$ be the activations of a layer on a mini-batch of $B$ examples, with $C$ channels and $P$ spatial positions, and $a_{ijk}$ the value on example $i$, channel $j$ and position $k$. Instance normalization computes, for each example and each channel on its own,

$$\mu_{ij} = \frac{1}{P}\sum_{k=1}^{P} a_{ijk}, \qquad s_{ij}^2 = \frac{1}{P}\sum_{k=1}^{P}\left(a_{ijk}-\mu_{ij}\right)^2,$$

$$\bar a_{ijk} = \frac{a_{ijk}-\mu_{ij}}{\sqrt{s_{ij}^2+\varepsilon}},$$

where $\bar a$ replaces $a$ in the layer and $\varepsilon$ is a constant added to the variance. Differently from batch normalization, the source applies the layer at test time as well.

```quote
In order to combine the effects of instance-specific normalization and batch normalization, we propose to replace the latter by the instance normalization (also known as “contrast normalization”) layer:

$$y_{tijk}=\frac{x_{tijk}-\mu_{ti}}{\sqrt{\sigma_{ti}^{2}+\epsilon}},\quad\mu_{ti}=\frac{1}{HW}\sum_{l=1}^{W}\sum_{m=1}^{H}x_{tilm},\quad\sigma_{ti}^{2}=\frac{1}{HW}\sum_{l=1}^{W}\sum_{m=1}^{H}(x_{tilm}-mu_{ti})^{2}.$$

(3)

We replace batch normalization with instance normalization everywhere in the generator network $g$. This prevents instance-specific mean and covariance shift simplifying the learning process. Differently from batch normalization, furthermore, the instance normalization layer is applied at test time as well.
```

> [!notation]
> - $a$ — the activations of a layer, before normalization; $a_{ijk}$ is the value on example $i$, channel $j$ and spatial position $k$.
> - $C$ — the number of channels of the activations.
> - $P$ — the number of spatial positions of a feature map.
> - $\mu_{ij}$ — the mean of the activations of channel $j$ on example $i$, over its spatial positions.
> - $s_{ij}$ — the standard deviation of those activations, over the same positions.
> - $\bar a$ — the normalized activation, which replaces $a$ in the layer.
> - $\varepsilon$ — a constant added to the variance.

## Remarks

- The source writes `T` for the number of images in the batch, `W` and `H` for the spatial width and height, `i` for the feature channel, `j` and `k` for the two spatial indices, and `x` for the input tensor. This wiki keeps $t$ for training time and $H$ for the Hessian, so the note writes $B$ for the batch size, $C$ and $P$ for the number of channels and of spatial positions, $a$ for the activations, and $i$, $j$, $k$ for the three indices.
- The source also calls the layer contrast normalization, and introduces it for the generator of a fast style-transfer method, whose stated purpose is to remove instance-specific contrast information from the content image ([[ulyanov2016instance]], Section 1 and Section 2).
- In a convolutional layer the statistics are computed for each feature map of each example separately, where [[Batch normalization]] computes them for each feature map over the whole mini-batch and its spatial positions. The source keeps the layer at test time, where batch normalization is frozen and simplified out ([[ulyanov2016instance]], Section 1 and Section 2).
- The source's Eq. (2) for batch normalization and its Eq. (3) for instance normalization both write the layer without a gain and without a shift. The source does not say whether its instance normalization layer learns affine parameters, so this entry leaves `learned-scale` and `learned-shift` empty rather than recording that it has none.
