---
type: result
summary: In a laboratory of Gaussian mixtures, a trained denoiser passes from generating new samples to memorizing as its number of components grows, and the transition sits at about four fifths of the number of training samples.
rigor: empirical
provenance: published
source: "[[buchanan2025edge]]"
locator: "Section 4.1, Figures 2 and 3"
assumes: ["[[Isotropic Gaussian mixture]]", "[[Gaussian mixture denoiser]]", "[[Gaussian noising of a data distribution]]", "[[Denoising score matching]]", "[[Adam]]"]
shows: ["[[Memorization of the training set]]"]
quantity: ["[[Memorization ratio]]"]
architectures: ["[[Diffusion models]]"]
review: draft
---

Train a [[Gaussian mixture denoiser]] on $n$ samples from an [[isotropic Gaussian mixture]] in $d$ dimensions by [[denoising score matching]] with [[Adam]], generate samples with the reverse process, and measure the [[Memorization ratio|memorization ratio]] of the generated samples. As the number of components of the denoiser grows with everything else fixed, the ratio passes from near zero to near one in a narrow range of sizes: heavily underparameterized denoisers have similar training and test loss to the denoiser of the data distribution, and larger ones memorize nearly every sample. The first size at which at least half of the generated samples are memorized is the location of the transition, and across a grid of sample sizes, dimensions and numbers of modes it lies at about four fifths of the number of training samples.

```quote
The first and arguably most critical property of the trained denoisers in our laboratory is that there exists a phase transition from generalization to memorization as the model size increases, which we show in Figure 2. Namely, we observe in the rightmost panel that initially, heavily underparameterized trained denoisers exhibit statistical generalization (i.e., similar train and test loss to the ground truth denoiser $\bar{\bm{x}}_{\star}$); then, as the model size $M$ increases, we observe a rapid transition to memorization where the generated samples are memorized (nearly) 100% of the time (center and left panels).
[...]
Moreover, the recovered $\tilde{M}_{\mathrm{pt}}$ is always a linear function of $N$, namely $\tilde{M}_{\mathrm{pt}}(N,d,K,\tilde{\lambda})=(4/5)N$. Therefore, $M_{\mathrm{pt}}(N,d,K)\approx\tilde{M}_{\mathrm{pt}}(N,d,K,\tilde{\lambda})=(4/5)N$, demonstrating experimentally that the consequences of our hypothesis (e.g., (21)) do indeed hold.
```

## Method

The denoiser is a Gaussian mixture with as many components as the model has parameters, each with its own mean and a variance shared across components, and it is fitted at 26 noise levels of the variance-preserving process. The loss is weighted by the ratio of the squared scaling to the squared noise level, which is the noise-prediction weighting, the inner expectation over the added noise is estimated with 100 draws per sample, and training is full-batch Adam for 50,000 epochs with a learning rate that rises from zero to $10^{-3}$ over the first tenth of the epochs and falls linearly to $10^{-6}$ over the rest. Every model starts from a partial-memorization initialization, with a variance of $10^{-6}$ and the means set to random samples (Appendix H.1). The experiment in Figure 2 uses $n = 200$, $d = 50$ and 12 modes, and the prediction is fitted over 64 settings with $n$ from 50 to 200, $d$ from 30 to 60 and 3 to 12 modes, training 30 models of different sizes in each. Samples are drawn with the DDIM sampler of the source, and a sample counts as memorized when its distance to the nearest training sample is less than a third of the distance to the second nearest; a denoiser memorizes on average when at least half of its samples are memorized (Section 4 and Appendix H).

## Remarks

- The finding is a transition in the memorization ratio of samples, not a theorem about a trained network. The source trains denoisers from the Gaussian-mixture class, which is closed under the Bayes denoiser, and it says that extending the laboratory to intrinsic dimensionality and partial data replication is future work.
- The location of the transition is predicted from the approximate training losses of a partially memorizing denoiser and a generalizing one, not measured only: the source fits the loss weighting to its 64 settings and reports a train and test error below $2 \times 10^{-4}$ for the predicted fraction of the sample size.
- The source reports the same qualitative transition in a low-rank Gaussian mixture whose samples resemble monochromatic images (Section 4.2, Figure 5).
- The sizes and the optimizer settings are those of the experiment, and the source reports no condition on the regime in the sense of this wiki: the finding is about sizes, and the ratio four fifths is the one measured over the grid above.
