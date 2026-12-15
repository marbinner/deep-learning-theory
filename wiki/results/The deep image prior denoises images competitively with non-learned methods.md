---
type: result
summary: The deep image prior reaches PSNR close to non-learned denoisers on additive noise of strength 25 and exceeds CBM3D on a real-world noise benchmark, in the experiments of the source.
rigor: empirical
provenance: published
source: "[[ulyanov2020deep]]"
locator: "Section 3.1"
assumes: ["[[Image restoration task]]", "[[Deep image prior (definition)]]", "[[Hourglass convolutional generator (definition)]]", "[[Random initialization of the generator parameters]]", "[[Squared loss]]", "[[Adam]]", "[[A single degraded image is the only data]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [regime]
shows: ["[[Deep image prior]]"]
review: draft
---

With the [[deep image prior (definition)|deep image prior]] applied to [[image restoration task|denoising]] under a [[Squared loss|squared error]] data term and [[Adam]], an [[Hourglass convolutional generator (definition)|hourglass convolutional generator]] recovers clean images from noisy observations with PSNR competitive with non-learned denoisers. On a standard benchmark of 9 colored images with additive noise of strength $25$, the source reports a PSNR of $29.22$ after 1800 optimization steps, $30.43$ after averaging the restored images of the last iterations with an exponential sliding window of weight $0.99$, and $31.00$ when averaged over two optimization runs, against $31.42$ for CMB3D and $30.26$ for non-local means. On a benchmark of real-world non-Gaussian noise, with the architecture and hyperparameters of its Figure 6, the source reports $41.95$ PSNR against $30.13$ for CBM3D.

```quote
We evaluate our denoising approach on the standard dataset22
[...]
consisting of 9 colored images with noise strength of $\sigma=25$. We achieve a PSNR of $29.22$ after 1800 optimization steps. The score is improved up to $30.43$ if we additionally average the restored images obtained in the last iterations (using exponential sliding window). If averaged over two optimization runs our method further improves up to $31.00$ PSNR. For reference, the scores for the two popular approaches CMB3D [12] and Non-local means [9], that do not require pretraining, are $31.42$ and $30.26$ respectively.
[...]
To validate if the deep image prior is suitable for denoising images corrupted with real-world non-Gaussian noise we use the benchmark of [46]. Using the same architecture and hyper-parameters as for fig. 6 we get $41.95$ PSNR, while CBM3D’s score is only $30.13$.
```

## Method

Denoising uses the quadratic data term $E(x; x_0) = \lVert x - x_0 \rVert^2$ and the formulation of Equation (4), in blind mode without a model of the noise (Section 3.1). The standard denoising benchmark is the nine color images with noise strength $\sigma = 25$ of the source's footnote 2; after 1800 steps the restored image is averaged over the last iterations with an exponential sliding window of weight 0.99 for the improved score, and also averaged over two optimization runs for the final one. The real-noise benchmark is the one of reference [46] of the source, run with the architecture and hyperparameters of Figure 6: input $z$ uniform on $[0, 0.1]$ of size $3 \times W \times H$, encoder and decoder filter counts $[8, 16, 32, 64, 128]$, kernel sizes $3$, skip connections at the two deepest scales, bilinear upsampling, $\sigma_p = 1/30$, 2400 iterations and learning rate $0.01$ (Section 4). The network is an hourglass encoder-decoder with Adam in both experiments.

## Remarks

- The benchmark numbers are PSNR on the 9-image standard set of the source; the source reports no error bars.
- The real-noise comparison is against CBM3D alone, and the source reports that the exact architecture matters for this benchmark ([[Different generator architectures impose different deep image priors]]).
- The source states that its method does not require a model of the degradation, which is what allows the same quadratic objective to be used for both benchmarks.
