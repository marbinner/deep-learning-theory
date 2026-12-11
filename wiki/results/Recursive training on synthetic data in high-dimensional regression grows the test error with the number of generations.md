---
type: result
summary: "In high-dimensional recursive ridge regression, the test error of the downstream predictor grows with the number of generations of synthetic data; ridge regularization slows but does not stop the growth."
rigor: proved
kind: theorem
provenance: published
source: "[[dohmatob2024model]]"
locator: "Theorems 4.1, 4.6 and 5.2"
assumes: ["[[Recursive training on generated data]]", "[[Linear model with additive noise]]"]
independent-of: [initialization, objective]
quantity: ["[[Test error of a linear predictor]]"]
uses: ["[[Recursive training on generated data]]"]
about: "[[Model collapse]]"
review: draft
---

Let the inputs be Gaussian with covariance $\Sigma$ and the labels linear with noise of variance $\sigma^2$, and let a sequence of synthetic-data generators be fitted by ordinary least squares, each on a sample of size $T_0$ drawn from the distribution the previous generation's generator defines. Let the downstream model be ridge regression, with penalty $\lambda$, fitted on $T$ samples of the $n$-fold fake data. In the high-dimensional limit, the test error of the downstream predictor is the clean-data test error plus a term proportional to the number of generations:

$$E_{\mathrm{test}}(\widehat{w}_n^{\mathrm{pred}}) \simeq \frac{\sigma^2 q}{1 - q} + \frac{n\, \sigma_0^2\, q_0}{1 - q_0} , \quad q = \frac{d}{T},\ q_0 = \frac{d}{T_0} ,$$

for the unregularized case, and in general the test error is a bias term plus a variance term plus $n \sigma_0^2 \rho$, with the bias growing with the number of generations. With heavy-tailed (power-law) features and no label noise, the test error grows as a power of the number of generations, and the optimal ridge penalty $\lambda \asymp T^{-\ell_\star}$ with $\ell_\star = \min((\gamma - \alpha)\ell_{\mathrm{crit}}, \beta)$ balances the two terms: the error still grows with the number of generations, at a slower rate than with the clean-data penalty, and with the clean-data penalty it can diverge.

> [!notation]
> - $T_0$ — the number of samples each generation of the synthetic-data generator is fitted from.
> - $T$ — the number of samples the downstream ridge predictor is fitted on.
> - $q$ — the ratio $d / T$ of the input dimension to the number of samples, the dimension ratio of the downstream fit; $q_0 = d / T_0$ for the generator's fit. The source writes this ratio with its own symbol.
> - $E_{\mathrm{test}}$ — the test error of a predictor, defined in [[Test error of a linear predictor]].
> - $\rho$ — the coefficient of the term proportional to the number of generations in the general high-dimensional formula.
> - $\alpha$, $\gamma$ — the exponents of the power-law covariance spectrum of the heavy-tailed features, written with its own symbols in the source.
> - $\beta$ — the exponent of the tail of the feature covariance, in the source's Corollary 5.3.

```quote
Theorem 4.1 .

For an $n$-fold fake data generation process with $T_{0}\geq d+2$ samples, the test error for the linear predictor $\widehat{w}_{n}^{pred}$ given in (7) learned on $T\geq d+2$ samples, with $\lambda=0$ (i.e unregularized), is given by

$\displaystyle E_{test}(\widehat{w}_{n}^{pred})\simeq\frac{\sigma^{2}\phi}{1-\phi}+{\color[rgb]{1,0,0}\frac{n\sigma_{0}^{2}\phi_{0}}{1-\phi_{0}}},$

(8)

$\displaystyle\text{ with }\phi=\frac{d}{T},\,\phi_{0}=\frac{d}{T_{0}}.$

The first term $E_{test}(\widehat{w}_{0}^{pred})\simeq\sigma^{2}\phi/(1-\phi)$ corresponds to the usual error when the downstream model is fitted on clean data (see Hastie et al. (2022), for example). The additional term $n\sigma_{0}^{2}\phi_{0}/(1-\phi_{0})$, proportional to the number of generations $n$, is responsible for model collapse.
```

## Proof

The source proves Theorem 4.1 by an exact computation of the ordinary-least-squares estimator on the fake data; Theorem 4.6 generalizes it to any ridge penalty in the high-dimensional limit by random matrix theory (the RMT limit, its Eq. (17)), and Theorem 5.2 does the same for power-law covariance spectra, with the optimal exponent of the ridge penalty from Corollary 5.3.

## Remarks

- The setting is a linear generator, not a full generative model: each generation of synthetic data is produced by a linear map fitted on the previous generation's synthetic data, and the downstream model is ridge regression. The source says its analysis is a "solid analytical handle for demystifying the model collapse phenomenon as a modification of usual scaling laws caused by fake / synthesized training data".
- The growth term is proportional to the number of generations $n$ and to the noise $\sigma_0^2$ of the synthetic-data generator: with a noiseless generator and enough data for it ($T_0 \ge d$), the bias term does not grow with $n$ (its Theorem 4.6, and its Figure 3); with independent design matrices across generations, it grows (its Theorem 4.9).
- The source's Remark 4.2 notes that giving the synthetic-data generator a growing data budget ($T_m = mT$) keeps the growth to a logarithm: it trades data for deterioration rather than avoiding collapse.
- This is the regression counterpart of the Gaussian collapse: the test error, not the distribution, is the quantity that grows, and the growth is linear in the number of generations at fixed sample size.
