---
type: result
summary: A U-Net trained on 256 CelebA faces with frozen noises copies about half of its samples after 10,000 steps, and none when an L2 penalty is set to the n-th eigenvalue of its current tangent kernel.
rigor: empirical
provenance: published
source: "[[urfin2026first]]"
locator: "Section 3.2, Figure 5; Appendix E.3, Figure 13"
assumes: ["[[CelebA]]", "[[U-Net]]", "[[Finitely many frozen noise copies of each training example]]", "[[Adam]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
unreported: [initialization]
architectures: ["[[Diffusion models]]"]
shows: ["[[Memorization of the training set]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]"]
review: draft
---

Train a [[U-Net]] of finite width with [[Adam]] on $n = 256$ grayscale [[CelebA]] faces, with eight [[Finitely many frozen noise copies of each training example|frozen noise copies]] of each. During training compute the matrix of its [[Neural tangent kernel (definition)|tangent kernel]] at the current parameters on the noised training inputs.

- The eigenvalues form two groups with a gap near the $n$-th, at initialization and throughout training, while the fraction of generated samples that copy a training image goes from 0 to 0.86.
- Add a squared penalty on the parameters whose strength is the $n$-th eigenvalue of this matrix, computed again every 1,000 steps. The fraction of copies then stays exactly zero for 10,000 steps, where it reaches about 0.5 without the penalty. The test loss is not worse.

```quote
$f_{\mathrm{mem}}$ remains exactly zero over $10{,}000$ training steps (compared to $\approx 0.5$ with no regularization) without sacrificing the test loss (see Appendix E.3), and the second bulk gets progressively smoothed out during training.
```

## Method

The network has three residual blocks, a base width of 32 and channel multipliers 1, 2 and 4. It is trained at a learning rate of $10^{-4}$ for 60,000 steps on the flow-matching form of the denoising loss. The kernel matrix is estimated with 16 random projections of the output, at one level of noise in Figure 5 and at every level of a grid for the penalty. Copies are counted as in [[The rank at which a convolutional kernel denoiser starts copying training faces grows in proportion to the sample size]], from generation started at the training noises.

## Remarks

- **What is learned.** The network is trained in full, and its kernel changes during training, so this is outside the lazy regime. The training set and the noises are fixed. The time is that of training.
- The first item is a correlation: the gap is there before, during and after the onset of copying. The second item is an intervention, and it speaks for the reading that the small eigenvalues carry the memorization. The penalty also shrinks the parameters as a whole, and the source reports no comparison with a constant penalty of the same average strength.
- One training set size and one network are reported, so the experiment does not test how the time of copying grows with $n$.
