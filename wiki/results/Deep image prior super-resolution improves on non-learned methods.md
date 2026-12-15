---
type: result
summary: On Set5 and Set14 at 4x and 8x super-resolution, the deep image prior does considerably better than non-trained methods and remains below learning-based ones, and removes ringing and cartoon artifacts of basic alternatives.
rigor: empirical
provenance: published
source: "[[ulyanov2020deep]]"
locator: "Section 3.2, Tables 1 and 2"
assumes: ["[[Image restoration task]]", "[[Deep image prior (definition)]]", "[[Hourglass convolutional generator (definition)]]", "[[Random initialization of the generator parameters]]", "[[Squared loss]]", "[[Adam]]", "[[A single degraded image is the only data]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [regime]
shows: ["[[Deep image prior]]"]
review: draft
---

For single-image super-resolution of a low-resolution image $x_0$ with an upsampling factor of $4$ or $8$, [[Deep image prior (definition)|deep image prior]] with an [[Hourglass convolutional generator (definition)|hourglass convolutional generator]], the downsampling operator $d$ in the [[Squared loss|squared]] data term $E(x; x_0) = \lVert d(x) - x_0 \rVert^2$, and [[Adam]] recovers high-resolution images. On the Set5 and Set14 benchmarks the source reports that the method, while still outperformed by learning-based approaches, does considerably better than non-trained methods such as bicubic upsampling, and visually closes most of the gap to trained networks. In its comparison with pixel optimization and a total variation prior (Figure 9), the source reports that the deep image prior result does not have ringing artifacts or the cartoon effect.

```quote
We compute PSNRs using center crops of the generated images (tables 2 and 1). While our method is still outperformed by learning-based approaches, it does considerably better than the non-trained ones (bicubic, [19], [27]). Visually, it seems to close most of the gap between non-trained methods and state-of-the-art trained ConvNets (c.f. figs. 1 and 8).
[...]
In fig. 9 we compare our deep prior to non-regularized solution and a vanilla TV prior. Our result do not have both ringing artifacts and cartoonish effect.
```

## Method

The data term is $E(x; x_0) = \lVert d(x) - x_0 \rVert^2$, where $d$ downsamples an image by the factor $t$ (Equation (5)); in the experiments $d$ is a fixed convolutional layer that applies low-pass filtering with a Lanczos2 kernel and resampling (Section 4). Evaluation uses center crops of the generated images on the Set5 and Set14 datasets at scaling factors 4 and 8 (Section 3.2, Tables 1 and 2). The default super-resolution architecture uses an input $z$ uniform on $[0, 0.1]$ of size $32 \times W \times H$, five encoder and decoder stages with $128$ filters each, kernel size $3$, skip connections of four filters and kernel size $1$, bilinear upsampling, $\sigma_p = 1/30$, 2000 iterations and learning rate $0.01$; for $8\times$ the input noise standard deviation is $1/20$ and the number of iterations is $4000$ (Section 4). The optimizer is Adam.

## Remarks

- The source reports the comparison with trained methods as qualitative plus PSNR tables; it says GAN-based methods can hallucinate fine details, which its method cannot because it uses no information about high-resolution images.
- The source notes that super-resolution is ill-posed because infinitely many high-resolution images reduce to the same low-resolution observation, and the reparametrization selects among the minimizers.
- The source's Figure 9 comparison to the TV prior is visual; Tables 1 and 2 also list PSNR for a TV prior.
