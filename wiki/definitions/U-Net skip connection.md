---
type: definition
kind: object
family: connection
summary: The connection of a U-Net that concatenates the cropped feature maps of the contracting path with the upsampled feature maps of the expanding path, at the same resolution.
axis: architecture
source: "[[ronneberger2015unet]]"
locator: "Section 2"
topology: other
streams: 1
mixing: fixed
constraint: "The feature maps of the contracting path are cropped before the concatenation, because every convolution loses border pixels."
review: draft
---

A **U-Net skip connection** is the connection by which the [[U-Net]] hands the features of its contracting path to its expanding path: at every step of the expanding path, the upsampled feature maps are concatenated with the feature maps of the contracting path at the same resolution, after those have been cropped. With $e$ the feature maps the contracting path has at a resolution, $u$ the upsampled feature maps of the expanding path at the same resolution, and $g$ the two $3\times3$ convolutions, each followed by a rectified linear unit, that the expanded step applies next, the decoder's block computes

$$y = g\bigl([\,u,\ \operatorname{crop}(e)\,]\bigr),$$

where $[\,\cdot\,]$ is the concatenation of its arguments along the channels, so the block reads both resolutions' features side by side rather than adding them as a [[Residual connection]] does. The source gives no equation for it; this is its Section 2 written out.

```quote
Every step in the expansive path consists of an upsampling of the feature map followed by a 2x2 convolution (“up-convolution”) that halves the number of feature channels, a concatenation with the correspondingly cropped feature map from the contracting path, and two 3x3 convolutions, each followed by a ReLU. The cropping is necessary due to the loss of border pixels in every convolution.
```

> [!notation]
> - $e$, $u$ — the feature maps of the contracting path and the upsampled feature maps of the expanding path at one resolution of a [[U-Net]].
> - $\operatorname{crop}$ — the operation that removes the border pixels a convolution of the contracting path has lost, so that the two feature maps have the same size.
> - $g$ — the pair of $3\times3$ convolutions, each followed by a rectified linear unit, that a step of the expanding path applies after the concatenation.

## Remarks

- The source writes no equation for the concatenation; the formula above reads its Section 2 into this wiki's notation. The cropping removes the border pixels that the unpadded convolutions of the contracting path have lost, so that the two feature maps have the same size ([[ronneberger2015unet]], Section 2).
- Section 1 of the source states the reason for the connection: to localize, high resolution features from the contracting path are combined with the upsampled output, and a successive convolution layer learns to assemble a more precise output from them; the many feature channels of the upsampling part propagate context information to the higher resolution layers.
- The paper writes no parameters for the connection itself: Figure 1 marks the copied feature maps as "copied", and the only operation the concatenation feeds is the pair of convolutions that follows it (Section 2).
- The paper reports no ablation of the connections: Section 2 states the architecture and Section 4 its experiments, and nothing in the paper varies the connections or measures their effect.
