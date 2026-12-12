---
type: definition
kind: procedure
family: regularizer
summary: "A regularizer that drops, during training, contiguous square regions of each feature map of a convolutional network, instead of independent units, and rescales the kept activations."
axis: algorithm
source: "[[ghiasi2018dropblock]]"
locator: "Section 3, Algorithm 1"
penalizes: "the activations of a feature map during training: each training pass zeroes a contiguous square region of every feature map and rescales the rest, so a region of the map carries no evidence for one pass"
stochastic: yes
review: draft
---

**DropBlock** is a regularizer for [[Convolutional networks|convolutional networks]] that drops, during training, contiguous square regions of each feature map instead of independent units, as [[Dropout (definition)|dropout]] does; the paper that introduces it reads the spatial correlation of the activations of a convolutional layer as the reason dropout leaves information flowing through neighbouring units ([[ghiasi2018dropblock]], Section 1). Let $A$ be the output activations of one feature map of a layer, on an $s \times s$ grid, $c$ the side of the dropped square, and $\gamma$ the parameter of the seed mask. One training pass draws a seed mask $M$ whose entries $M_{ij}$ are independent Bernoulli variables that are zero with probability $\gamma$, expands every zero entry to a $c \times c$ square of zeros lying fully inside the grid, and computes the masked activations

$$\hat A = \frac{(M \odot A) \, s^2}{(s - c + 1)^2},$$

where $\odot$ is the elementwise product: the mask zeroes the $c \times c$ square around each sampled zero seed, and the features are divided by the count of the mask entries that are one. Nothing is dropped at inference. The seed probability $\gamma$ is not set directly: the source computes it from a target `keep\_prob`, the probability with which a unit is kept as in dropout, as

$$\gamma = \frac{1 - \mathrm{keep\_prob}}{c^2} \cdot \frac{s^2}{(s - c + 1)^2},$$

an approximation that neglects the overlap of the expanded blocks, and decreases `keep\_prob` linearly from $1$ to its target over training. In the experiments of [[ghiasi2018dropblock]] the square is applied to the activations of the layers of the last feature groups of a residual network, in the convolution branches and in the skip connections, with a square of side $7$ and `keep\_prob` $= 0.9$ (Section 4.1.1); the source estimates `keep\_prob` between $0.75$ and $0.95$ in its experiments and computes $\gamma$ from it (Section 3).

```quote
DropBlock is a simple method similar to dropout. Its main difference from dropout is that it drops contiguous regions from a feature map of a layer instead of dropping out independent random units. [...] DropBlock has two main parameters which are $block\_size$ and $\gamma$. $block\_size$ is the size of the block to be dropped, and $\gamma$, controls how many activation units to drop. [...] Randomly sample mask $M$: $M_{i,j}\sim Bernoulli(\gamma)$. For each zero position $M_{i,j}$, create a spatial square mask with the center being $M_{i,j}$, the width, height being $block\_size$ and set all the values of $M$ in the square to be zero (see Figure 2). [...] Apply the mask: $A=A\times{M}$. Normalize the features: $A=A\times\textbf{count}({M})/\textbf{count\_ones}(M)$
```

> [!notation]
> - $A$ — the output activations of one feature map of a layer, on an $s \times s$ grid of spatial positions; the source writes them `A`.
> - $\hat A$ — the activations of the feature map in one training pass, after the mask and its rescaling.
> - $M$ — the mask of one training pass: one entry per position of the feature map, zero on the dropped squares and one elsewhere.
> - $c$ — the side of the dropped square, in positions of the feature map; the source writes it `block\_size`.
> - $s$ — the side of the feature map, in positions; the source writes it `feat\_size`.
> - $\gamma$ — the probability that a seed entry of the mask is zero.

## Remarks

- The source writes the mask multiplication as `A = A × M` and the rescaling as `A = A × count(M) / count_ones(M)` (Algorithm 1), where `count` and `count_ones` count the entries of the mask; the formula above writes the same two steps with the elementwise product $\odot$, and its factor $(s-c+1)^2/s^2$ is this note's own computation of the fraction of the mask that is one after the expansion of the squares, from the size of the valid seed region that Equation (1) gives. The source says the mask is sampled only from the region in which each sampled entry can expand to a square fully contained in the feature map (Figure 2).
- The source's $\gamma$ is the probability that a seed entry is zero, so that a larger $\gamma$ drops more; Equation (1) of the source computes it from the target `keep\_prob` and is an approximation, because the expanded squares overlap (Section 3, "Setting the value of $\gamma$"). The source decreases `keep\_prob` linearly from $1$ to its target during training, which it finds more robust than a fixed value (Section 3, "Scheduled DropBlock").
- At inference nothing is dropped, which the source reads as evaluating an averaged prediction across the exponentially-sized ensemble of sub-networks, each of which does not see contiguous parts of feature maps (Section 3).
- The source sets one constant `block\_size` for all feature maps regardless of their resolution, and notes that DropBlock resembles dropout when `block\_size` is $1$ and SpatialDropout when `block\_size` covers the full feature map (Section 3, "Setting the value of `block\_size`"). In the ImageNet experiments it is applied with `block\_size` $= 7$ to the last two feature groups of ResNet-50, in the convolution branches and in the skip connections, with $\gamma$ reduced by a factor of $4$ for the earlier of the two groups (Section 4.1.1).
- The source applies it after the batch normalization layers of the cells of the last $50\%$ of AmoebaNet-B, with `block\_size` $= 11$ and `keep\_prob` $= 0.9$ (Section 4.1.2), to the ResNet-FPN backbone of RetinaNet for COCO detection (Section 4.3) and, for PASCAL VOC semantic segmentation, to a segmentation model that adopts a RetinaNet implementation with a ResNet-FPN backbone (Section 4.4).
- Like [[Dropout (definition)]] and [[DropConnect]], DropBlock changes what a training pass computes and adds no term to the loss, so its axis is `algorithm`; [[Stochastic depth]] is the same kind of regularizer over the depth of a residual network. The paper reports that DropBlock works better than dropout in regularizing convolutional networks, and demonstrates it on ImageNet classification and COCO detection (Abstract, Sections 4.1.1, 4.3, 5).