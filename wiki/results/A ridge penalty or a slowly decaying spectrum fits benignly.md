---
type: result
summary: "For ridgeless kernel regression with a positive ridge parameter, or with a spectrum that decays like i to the minus one times a power of a logarithm, the limiting test error is the noise variance: the overfitting is benign."
rigor: heuristic
provenance: published
source: "[[mallinar2022benign]]"
locator: "Theorem 3.1, clause 1"
assumes: ["[[Gaussian design ansatz]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[Additive label noise with mean zero]]"]
independent-of: [initialization, regime]
shows: ["[[Benign overfitting]]"]
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]", "[[Tempered and catastrophic overfitting]]"]
supports: ["[[A spectrum that decays slower than every power law fits benignly]]"]
review: draft
---

Keep the setup of [[The cost of overfitting is bounded by the overfitting coefficient]]: the same [[Kernel ridge regression (definition)|kernel ridge regression]], the same [[Gaussian design ansatz]], the same [[Squared loss|squared loss]] and the same [[Additive label noise with mean zero|label noise]] of variance $\sigma^2 > 0$, with the target expanded in the eigenbasis of the kernel and placing no weight on the eigenmodes of value zero, as Assumption A.1 of the source requires. Suppose that the ridge penalty is positive, or that it is zero and the eigenvalues of the kernel decay like $i^{-1}$ times a power of a logarithm that grows without bound, $\nu_i = i^{-1}\log^{-c} i$ with $c > 1$. Then the limiting risk of the fit is

$$\lim_{n \to \infty} R(\hat{f}_{\mathrm{pen}}) = \sigma^2 .$$

The fit reaches the noise variance in the limit, which is the risk of the best predictor of the labels: the extra cost of interpolating the noise vanishes as the sample size grows, and this is [[Benign overfitting]]. The positive penalty does it whatever the spectrum is; the spectrum with the logarithmic correction is the boundary case, and the source says that no well-known kernel in a finite dimension has a decay slower than every power law with exponent greater than one, so finding one in closed form is an open problem.

```quote
The works obtaining this result [...] make certain approximations common in the statistical physical literature. The main one is the universality assumption that the eigenfunctions can be replaced by structureless Gaussian random variables without changing the statistics of test risk [...] If $\delta>0$ or $\lambda_{i}=i^{-1}\log^{-\alpha}i$ for some $\alpha>1$, then $\lim\limits_{n\rightarrow\infty}\mathcal{E}_{n}=\sigma^{2}$.
```

> [!notation]
> - $c$ — the exponent of the power of the logarithm in the spectrum: the source writes it `alpha`, and $c$ is used here because `alpha` is the learning rate in this wiki.

## Derivation

In the source, Theorem 3.1 with its clause 1 and its proof in Appendix A. The proof shows that the asymptotic risk is dominated by the noise, so that the target coefficients drop out, and then shows that the effective regularization constant of the risk estimate makes the share of every mode with a positive eigenvalue tend to one, which leaves the noise variance alone.

## Remarks

- The source writes the ridge penalty as `delta`, the kernel eigenvalues as `lambda_i` and the exponent of the logarithm as `alpha`; this note writes the penalty as [[The cost of overfitting is bounded by the overfitting coefficient|that note]] does and $c$ for the exponent, because the wiki's `lambda` is the ridge penalty ([[Notation for training]]) and its `alpha` the learning rate. The clause is stated for the source's estimate `\mathcal{E}_{n}` of the risk, which the wiki's results write as the risk under the [[Gaussian design ansatz]].
- The result is marked `heuristic` for the reason [[The cost of overfitting is bounded by the overfitting coefficient]] gives: it is proved about the omniscient risk estimate, which the source derives from a statistical-physics calculation and calls nonrigorous, and its proof rests on the [[Gaussian design ansatz]], which the source's own Limitations section says ought to be checked for each kernel.
- The source notes that its spectral condition for benignness is precisely the condition of Theorem 6.1 of [[bartlett2020benign]]: that paper's result that a power-law decay with exponent greater than one is not benign is here refined to the tempered case of [[A power-law kernel spectrum is tempered with a fixed excess]].
- The source contrasts this with ridgeless kernel regression with the Gaussian kernel, whose spectrum decays faster than any power law and which is therefore [[Catastrophic overfitting|catastrophic]], and with early stopping, which acts as an effective ridge for wide networks and so gives benign fitting.
- The noise variance $\sigma^2$ is the risk that the fit reaches in the limit; it is the [[Bayes risk]] of the squared loss when the labels are the target plus noise of mean zero, which is what [[Additive label noise with mean zero]] says.