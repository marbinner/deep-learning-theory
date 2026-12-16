---
type: result
summary: "On the Task2 contest models, weighting each layer's spectral exponent by its log largest eigenvalue removes the reversal between the exponent, the log spectral norm and test accuracy when depths are pooled."
rigor: empirical
provenance: published
source: "[[martin2021postmortem]]"
locator: "Section 4.3, Figure 7"
assumes: ["[[CIFAR-10]]", "[[SVHN]]", "[[The contest models are VGG-like or Network-in-Network convolutional networks]]", "[[Contest solver and regularization hyperparameters vary at fixed depth]]"]
unreported: [initialization, regime]
shows: ["[[Heavy-tailed self-regularization]]"]
quantity: ["[[Power-law exponent of a weight spectrum]]"]
frameworks: ["[[Random matrix theory]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Heavy-tailed self-regularization]]", "[[Heavy tails and predictive quality]]"]
review: draft
---

On the same contest models — 96 VGG-like models on [[CIFAR-10]] and 54 models with stacked $1\times 1$ convolutional layers on [[SVHN]], partitioned into fixed-depth subgroups — the weighted exponent $\hat{\alpha}$ is the average over layers of each layer's fitted power-law exponent times the logarithm of that layer's largest eigenvalue. The source reports that the Simpson's paradox of the Task2 models disappears when the data are analysed with $\hat{\alpha}$ instead of the mean exponent or the mean log spectral norm: while each component reverses sign on its own when depths are pooled, the weighted combination "corrects for" the paradoxes observed in the component metrics (Section 4.3, Figure 7).

```quote
Recall that AlphaHat may be viewed either as
a weighted Alpha (weighted by the layer $\lambda^{max}_{l}$) or as
a weighted LogSpectralNorm (weighted by the layer $\alpha_{l}$).
As a weighted Alpha, the spectral norm weighting corrects for the fact that Alpha is scale-invariant, accounting for the variation in the scale of each weight matrix across different layers.
As a weighted LogSpectralNorm, the $\alpha$ weighting corrects for the fact that the LogSpectralNorm is anti-correlated with the test accuracy when varying the regularization hyperparameters.
In either case, this combination “corrects for” the Simpson’s paradoxes observed in
Figures 4 and 5.
```

## Method

For each layer, the exponent $\alpha_l$ and the largest eigenvalue $\lambda_{\max,l}$ of the normalized correlation matrix are fitted from the empirical spectral density as in [[The weight matrices of trained networks have heavy-tailed eigenvalue spectra]]; the weighted exponent is

$$\hat{\alpha} = \frac{1}{L}\sum_{l=1}^{L} \alpha_l \log_{10}\lambda_{\max,l}.$$

> [!notation]
> - $\alpha$ — the power-law exponent fitted to a layer's empirical spectral density, as in [[Power-law exponent of a weight spectrum]].
> - $\hat{\alpha}$ — the weighted power-law exponent: the average over layers of each layer's exponent times the log of its largest eigenvalue.

Test accuracy is plotted against $\hat{\alpha}$ overall and separately in each fixed-depth subgroup for Task1 and Task2 (Section 4.3, Figure 7; the source notes similar results for `LogAlphaShattenNorm`). The source uses the contest's reported accuracies without retraining and without access to the hidden test data.

## Remarks

- The result is an observation about how a metric behaves on one corpus, not a derivation that the weighted exponent is a better predictor of generalization error. The source itself says the combination "likely" explains the earlier success of $\hat{\alpha}$ on broader corpora (Section 4.3), and calls for better extraction of location, scale and shape parameters as future work (Section 3.1).
- Because the weight is the log spectral norm, $\hat{\alpha}$ is not a pure shape metric: it responds to both the shape and the scale of the weight spectrum. The result therefore shows one combination that avoids the reversal, not that the exponent alone predicts test accuracy after scale is controlled.
