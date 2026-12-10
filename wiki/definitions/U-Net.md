---
type: definition
kind: object
axis: architecture
summary: A convolutional encoder-decoder with skip connections between blocks of the same resolution, used as the denoiser in diffusion models.
source: "[[kadkhodaie2024generalization]]"
locator: "Section 2.2 and Appendix A.1"
review: draft
---

A **U-Net** is a convolutional network with an encoder that downsamples the image and a decoder that upsamples it, joined by skip connections between encoder and decoder blocks at the same resolution. In the source, each block has two convolutional layers followed by a ReLU non-linearity and bias-free batch normalization, each encoder block is followed by $2 \times 2$ downsampling and a doubling of the channels, and each decoder block by $2 \times 2$ upsampling and a halving of the channels. The source's U-Net has three encoder blocks, one mid-level block and three decoder blocks, and $7.6$ million parameters.

```quote
We used a UNet architecture (Ronneberger et al., 2015), which is composed of $3$ convolutional encoder and decoder blocks with rectifying non-linearities.
```

## Remarks

- The source's main text says "3 convolutional encoder and decoder blocks"; Appendix A.1 describes three encoder blocks, one mid-level block and three decoder blocks.
- The U-Net is the architecture of the denoiser, not of the data distribution. The same U-Net is trained at every noise level in the source, without the noise level as an input.
- This is the architecture used in the source's experiments, not a claim that every diffusion model uses a U-Net.
