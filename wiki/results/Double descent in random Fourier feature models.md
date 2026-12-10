---
type: result
summary: On MNIST, random Fourier features fitted by minimum-norm least squares have a test risk that peaks where the number of features equals the number of samples, then falls below the bottom of the classical U.
rigor: empirical
provenance: published
source: "[[belkin2019reconciling]]"
locator: "Section 2 and Figure 2"
assumes: ["[[MNIST]]", "[[Random features model (definition)]]", "[[Gaussian first-layer weights]]", "[[Minimum-norm least squares estimator]]", "[[Squared loss]]"]
shows: ["[[Double descent]]"]
models: ["[[Random features model]]"]
review: draft
---

In the [[Random features model (definition)|random features model]] with [[Gaussian first-layer weights]], fitted on [[MNIST]] by [[Minimum-norm least squares estimator|minimum-norm least squares]] on the [[squared loss]], the test risk as a function of the number $m$ of features behaves as follows. For $m < n$ it follows the classical U-shaped curve, with a peak at the interpolation threshold $m = n$. Above it every $m$ fits the training data exactly, and the test risk falls as $m$ grows, going below the risk at the bottom of the U. The paper reports that the $\ell_2$ norm of the fitted coefficients is largest at the threshold and falls as features are added, and that the kernel machine, the limit $m \to \infty$, has lower test risk than any finite $m$.

```quote
We see that for small values of $N$, the test risk shows the classical U-shaped curve consistent with the bias-variance trade-off, with a peak occurring at the interpolation threshold $N=n$. [...] The interpolation regime connected with modern practice is shown to the right of the interpolation threshold, with $N\geq n$. The model class that achieves interpolation with fewest parameters ($N=n$ random features) yields the least accurate predictor. [...] But as the number of features increases beyond $n$, the accuracy improves dramatically, exceeding that of the predictor corresponding to the bottom of the U-shaped curve.
```

## Method

MNIST is subsampled to $n = 10^4$ training examples, and the ten classes are encoded one against the rest. The features are $\varphi(x; w) = \exp\left(\sqrt{-1}\langle w, x\rangle\right)$ with $w$ drawn from a normal distribution, so that the model has twice as many real parameters as features, and $m$ is swept from below to well above $n$. The coefficients minimize the squared loss, and when $m > n$, where the minimizer is not unique, the one of smallest $\ell_2$ norm is taken. The source reports the test risk under zero-one and squared loss, the $\ell_2$ norm of the coefficients and the training risk, for a single run, which the authors say was empirically highly consistent. Appendix C.1 gives the bandwidth of the feature distribution as $\sigma = 5$ for MNIST.

## Remarks

- The source writes `N` for the number of features and counts complex-valued features, so its `N` is this note's $m$, and the real parameters are twice the number of features.
- The main text samples the frequencies from the standard normal distribution, which is the condition above; Appendix C.1 states the distribution as $\mathcal{N}(0, \sigma^{-2} I)$ with $\sigma = 5$ for MNIST. This note's condition follows the main text, and the Method gives the bandwidth of the appendix.
- The same curve is reported for random Fourier features on CIFAR-10 and 20-Newsgroups (Figure 6) and on TIMIT and SVHN (Figure 7), for random ReLU features on MNIST and SVHN (Appendix C.2), for fully connected networks with one hidden layer (Appendix C.3 and Figure 4), for random forests (Section 3 and Appendix D), for L2-boosting (Appendix E) and for a synthetic model of periodic functions on the circle (Appendix C.4 and Figure 10).
- The peak is an observation, not a theorem. The paper's only theorem, [[Any interpolating function in the Gaussian-kernel RKHS is uniformly close to the target]], is for noiseless labels and functions in the Gaussian-kernel RKHS, and it bounds the approximation error of any interpolant rather than the risk of the curve.
- The paper notes that the curve is hard to see for networks in the underparameterized regime, because the non-convex ERM problem makes the result sensitive to initialization, and that regularization and early stopping attenuate or hide the peak.
