---
type: result
summary: Across pretrained model series of the same architecture, a smaller fitted power-law exponent of the weight spectra ranks models with higher reported test accuracy; the power-law-based metrics are best on the larger ResNet series.
rigor: empirical
provenance: published
source: "[[martin2020predicting]]"
locator: "Section 2.2, Table 1"
assumes: ["[[Production-scale networks trained on ImageNet or NLP tasks]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Heavy-tailed self-regularization]]"]
quantity: ["[[Power-law exponent of a weight spectrum]]"]
frameworks: ["[[Random matrix theory]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Heavy-tailed self-regularization]]"]
review: draft
---

For four series of pretrained models — VGG (6 models), ResNet (5) and DenseNet (4), trained on [[ImageNet]], and ResNet-1K (19), trained on ImageNet-1K — the reported Top1 test error regressed on the four quality metrics of the weight matrices gives the best fit, within each series, to the metrics built from the [[Power-law exponent of a weight spectrum|power-law exponent]] on the larger, more complex ResNet series: on ResNet-1K the weighted exponent $\hat{\alpha}$ has RMSE 1.8 against 2.4 for the log Frobenius norm and a Kendall rank correlation of $-0.89$ against $-0.79$, while the log spectral norm is the best of the four metrics on the smaller, simpler VGG and DenseNet series (Table 1 of the source). Across a broader corpus of 108 pretrained models on 5 vision datasets and 17 architectures, the power-law-based metrics are somewhat better on $R^2$ and much better on RMSE, though the fits range from good to uncorrelated across series (Table 3). The source states the assumption this rests on as the claim that "smaller exponents $\alpha$ correspond to more implicit self-regularization and better generalization".

```quote
Relatedly, previous work observed that smaller exponents $\alpha$ correspond to more implicit self-regularization and better generalization, and that we expect a linear correlation between $\hat{\alpha}$ and model quality
```

## Method

For each model the weight matrices are taken as distributed, the per-layer power-law exponents are fitted with the Clauset–Shalizi–Newman machinery as in [[The weight matrices of trained networks have heavy-tailed eigenvalue spectra]], and the four metrics — log Frobenius norm, log spectral norm, weighted exponent, log alpha-norm — are averaged over the layers. The metrics are regressed on the reported Top1 errors (Table 1), and similar results are obtained for the Top5 errors; the RMSE, $R^2$ and Kendall rank correlation are reported per series (Section 2.2, Table 1) and over the corpus (Section 2.4, Table 3). The test accuracies are the ones the model authors reported; the source takes them as given, does not reproduce or verify them, and does not have access to the training or test data.

## Remarks

- The correlation is across models that differ in architecture, data, training recipe and hyperparameters at once. The source's supplementary figures show "fits of varying quality, ranging from remarkably good to completely uncorrelated" across the model-dataset pairs, and the source reads the anomalies of poorly-trained models — rank collapse, decreased Frobenius mass, small spectral norms that a naive reading would call "smaller is better" — as distillation-like "damage" to otherwise good models rather than as evidence that smaller is better, and notes that the power-law-based metrics stay consistent even on less well-trained models, which it suggests using to identify when architectures need repair and when more or better data are needed.
- The direction of the claim matters: this result says the exponent *ranks* models of one series against each other, and the source is careful to call it a prediction of trends, not a measurement of a cause. [[A trained network with a smaller batch size has a more heavy-tailed spectrum and a higher test accuracy]] is the one place where the same direction is exhibited by changing a single knob, on a small model; [[A layer-wise learning-rate schedule that balances the spectral exponent improves test accuracy]] is the one place where training toward the exponent is itself the intervention.
- Poorly-trained models behave anomalously on the norm-based metrics — rank collapse, decreased Frobenius mass or unusually small spectral norms that a naive reading would call "smaller is better" — while the power-law-based metrics display more consistent behavior even on less well-trained models (Section 2.3); the source reads the anomalies as distillation-like "damage" to otherwise good models rather than as evidence that smaller is better, and suggests the metrics to identify when architectures need repair and when more or better data are needed.
