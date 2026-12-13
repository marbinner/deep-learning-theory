---
type: definition
kind: procedure
summary: The estimator that fits a noise predictor by minimizing the mean squared error between the added Gaussian noise and the predictor's output, over a network class, with one fixed noise scale and one fixed Gaussian vector per observation.
aliases: [Empirical noise-prediction risk minimization]
axis: algorithm
source: "[[gao2026local]]"
locator: "Section 2.4, Eq. (7)"
review: draft
---

**Empirical denoising risk minimization** fits a noise predictor by [[Empirical risk minimization|empirical risk minimization]] over a network class of functions from the noise-scale interval $[\mathrm{sigmin}, \mathrm{sigmax}]$ and the observation space to $\mathbb{R}^d$. For each of the $n$ observations, one draws a target from the target law $P$, one standard Gaussian vector, and one noise scale drawn log-uniformly in $[\mathrm{sigmin}, \mathrm{sigmax}]$, and keeps the Gaussian vector and the scale fixed throughout training; the noisy observation is the target plus the Gaussian vector times the noise scale. The triples of target, Gaussian vector and scale are independent and identically distributed across observations, and within each triple the three entries are mutually independent. The estimator is

$$\hat{\upsilon} \in \arg\min \frac{1}{n} \sum_{i=1}^{n} \lVert z_i - \upsilon(\mathrm{sigi}, x_i) \rVert^2 ,$$

where the minimum is over the network class, the index $i$ runs over the observations, and $z_i$, $\mathrm{sigi}$ and $x_i$ are its fixed Gaussian vector, its fixed noise scale and its noisy observation.

```quote
Fix a minimum noise scale $\underline{\sigma}\in(0,1/2]$ and a maximum noise scale $\overline{\sigma}\geq 1$, and set $\ell=\log(\overline{\sigma}/\underline{\sigma})$. For each target observation, draw one Gaussian vector and one log-uniform noise scale, and keep both draws fixed throughout training. [...]

The triples $(Y_{i},Z_{i},\sigma_{i})$, $i=1,\ldots,n$, are independent and identically distributed (i.i.d.). Within each triple, $Y_{i}$, $Z_{i}$, and $\sigma_{i}$ are mutually independent. For a nonempty neural network class $\mathcal{F}$ of measurable functions from $[\underline{\sigma},\overline{\sigma}]\times\mathbb{R}^{d}$ to $\mathbb{R}^{d}$, define [...]

$\hat{f}\in\arg\min_{f\in\mathcal{F}}\frac{1}{n}\sum_{i=1}^{n}\|Z_{i}-f(\sigma_{i},X_{i})\|_{2}^{2}.$ [...]
```

> [!notation]
> - $P$ — the target distribution: the law of one observation of the data, a probability law on $\mathbb{R}^d$.
> - $\upsilon$ — a noise predictor, a function of the noise scale and the observation; the symbol the source writes `f`.
> - $\hat{\upsilon}$ — the fitted noise predictor: the empirical minimizer over the network class. The source writes it `\hat{f}`; the wiki reserves $f$ for the output of the model.
> - $z_i$ — the $i$-th standard Gaussian vector: the noise added to the $i$-th target, drawn once per observation and kept fixed throughout training. The source writes it `Z_i`; the wiki reserves `Z` for Brownian motion, so this note writes the noise with the letter $z$ that the wiki does not reserve.
> - $\mathrm{sigi}$ — the $i$-th noise scale: drawn log-uniformly from the training interval once per observation and kept fixed. The source writes it `$\sigma_i$`; the wiki reads a decorated letter as the letter under it and reserves $\sigma$, so the scale gets an upright name.
> - $\mathrm{sigmin}$, $\mathrm{sigmax}$ — the smallest and the largest noise scale of the training interval, as [[A deep ReLU network approximates the denoiser across noise scales with size inverse to the stopping scale to the d]] declares them.

## Remarks

- The source writes the triples as `(Y_i, Z_i, \sigma_i)` and the noisy observations as `X_i`; this note writes them in words, the noise as $z_i$ and the noisy observations as $x_i$, because the wiki reserves `Y` for the output of a model, `X` for the input matrix and `Z` for Brownian motion.
- The objective is [[Denoising score matching]] in its noise-prediction form: at the minimizer over all functions the predictor is the conditional noise mean of $z$ given the noisy observation and the noise scale, and the score of the noisy distribution is recovered from it by dividing by the noise scale and changing the sign (Section 2.4, Eq. (2) of the source).
- Each observation contributes exactly one term to the sum, with its own fixed noise scale and Gaussian vector; the source contrasts this with estimators that average each observation's contribution over time and Gaussian noise, or that resample a data index for every importance-sampling draw (Section 1.2).
- The estimator is the global empirical minimizer over the class; the source proves that a measurable global minimizer exists for the network classes it uses (Lemma A.4) and says nothing about what an optimizer finds.
- The source measures the log-length of the training interval, the logarithm of the ratio of the largest to the smallest scale; this note leaves it unnamed, because the wiki reserves $\ell$ for the loss on one example, and no formula below uses it. The noise scale is drawn log-uniformly, so every dyadic band of scales carries the same weight in the empirical risk; the integrated squared denoising error that the results bound is measured with respect to $\mathrm{d}\sigma/\sigma$ over the same interval.