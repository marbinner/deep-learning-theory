---
type: definition
kind: object
axis: architecture
summary: A fully convolutional encoder-decoder generator that maps an input tensor of the same spatial resolution as its output to an image, with optional skip connections and LeakyReLU activations.
source: "[[ulyanov2020deep]]"
locator: "Section 4 and Section 2"
implies: ["[[Untrained convolutional generator]]"]
review: draft
---

An **hourglass convolutional generator** is a fully convolutional encoder-decoder network: an encoder reduces the spatial resolution by convolutional downsampling and a decoder restores it by upsampling, so the input tensor and the output image have the same spatial resolution. Its layers use LeakyReLU activations, and the network may have skip connections between the encoder and the decoder; the source calls it an “hourglass” architecture and says that it used such an architecture in all its experiments except where noted.

```quote
While other options are possible, we mainly experimented with fully-convolutional architectures, where the input $z\in\mathbb{R}^{C^{\prime}\times W\times H}$ has the same spatial resolution as the the output of the network $f_{\theta}(z)\in\mathbb{R}^{3\times W\times H}$.
We use encoder-decoder (“hourglass”) architecture (possibly with skip-connections) for $f_{\theta}$ in all our experiments except noted otherwise (fig. 21), varying a small number of hyper-parameters.
[...]
We use LeakyReLU [24] as a non-linearity. As a downsampling technique we simply use strides implemented within convolution modules.
```

## Remarks

- The source varies the details of the hourglass architecture across experiments: the number of layers, the number of filters, the kernel sizes, the upsampling operation (bilinear or nearest) and the presence of skip connections (Section 4, Figure 21 and the per-task settings).
- The source also uses a U-Net and a ResNet in one real-noise denoising comparison, and ResNet and U-Net variants in inpainting, and reports that the architecture changes the results strongly (Section 3.1 and Section 3.3).
