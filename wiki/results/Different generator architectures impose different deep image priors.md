---
type: result
summary: In the source's experiments the generator architecture changes deep image prior performance strongly, with an hourglass above a U-Net and ResNet on real noise and deeper encoders with fewer skip connections better for inpainting.
rigor: empirical
provenance: published
source: "[[ulyanov2020deep]]"
locator: "Section 3.1, Section 3.3 and Figure 14"
assumes: ["[[Image restoration task]]", "[[Deep image prior (definition)]]", "[[Untrained convolutional generator]]", "[[Random initialization of the generator parameters]]", "[[Squared loss]]", "[[Adam]]", "[[A single degraded image is the only data]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [regime]
shows: ["[[Deep image prior]]"]
review: draft
---

The architecture of the generator changes the results of the [[deep image prior (definition)|deep image prior]] by a large margin. On the real-world noise benchmark of the source, the hourglass architecture reaches $41.95$ PSNR, a U-Net reaches $35.05$ and a ResNet reaches $31.95$. In the inpainting comparison of Figure 14, the source finds that deeper encoder-decoder architectures give better results and that adding the kind of skip connections that help recognition tasks is highly detrimental for the deep image prior. The compared generators are untrained convolutional networks with the architectures named in the experiment ([[untrained convolutional generator]]).

```quote
We also use the deep image prior with different network architectures and get $35.05$ PSNR for UNet and $31.95$ for ResNet. The details of each architecture are described in section 4. Our hour-glass architecture resembles UNet, yet has less number of skip connections and additional BatchNorms before concatenation operators. We speculate that the overly wide skip-connections within UNet lead to a prior that are somewhat too weak and the fitting happens too fast; while the lack of skip-connections in ResNet leads to slow fitting and a prior that is too strong. Overall, this stark difference in the performance of different architectures emphasizes that different architectures impose rather different priors leading to very different results.
[...]
In fig. 14, we compare deep priors corresponding to several architectures. Our findings here (and in other similar comparisons) seem to suggest that having deeper architecture is beneficial, and that having skip-connections that work so well for recognition tasks (such as semantic segmentation) is highly detrimental for the deep image prior.
```

> [!notation]
> - $M$ — the binary mask of the inpainting task: an image-shaped array of zeros and ones marking the observed pixels.

## Method

For the real-noise denoising benchmark, the source reports the PSNR of its hourglass architecture and of a U-Net and a ResNet with the deep image prior, referring to Section 4 for the architecture details (Section 3.1). For inpainting, Figure 14 compares encoder-decoders of depths 6, 4 and 2, a ResNet of depth 8 and a U-Net of depth 5; the large-hole inpainting setup of Section 4 uses an input $z$ uniform on $[0, 0.1]$ of size $32 \times W \times H$, filter counts $[16, 32, 64, 128, 128, 128]$, decoder kernel sizes $5$, no skip connections, nearest-neighbor upsampling, $\sigma_p = 0$, 5000 iterations and learning rate $0.1$, with smaller depths obtained by removing the last layers. In the inpainting comparison the data term is the masked squared term $E(x;x_0)=\lVert (x-x_0)\odot M\rVert^2$ of Equation (6) with binary mask $M$; both experiments use the deep image prior with Adam.

## Remarks

- The source's explanation of the architecture effect is explicitly a speculation about the width of skip connections in the U-Net and the lack of skip connections in the ResNet; it reports the performance differences as observations.
- The source says that a wide range of hyperparameters and architectures give acceptable results, while the differences in the specific comparisons are large.
- The U-Net, ResNet and hourglass are the specific architectures compared; the condition named here is the general untrained convolutional generator they share.
- The source writes the binary mask as `m`; this wiki writes it $M$ because $m$ is the width.
