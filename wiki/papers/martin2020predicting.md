---
type: paper
title: "Predicting trends in the quality of state-of-the-art neural networks without access to training or testing data"
authors: [Charles H. Martin, Tongsu Peng, Michael W. Mahoney]
year: 2021
venue: "Nature Communications 12:4122 (2021)"
arxiv: "2002.06716"
doi: 10.1038/s41467-021-24025-8
summary: Regresses reported test accuracies of pretrained ImageNet and NLP models on four metrics of the weight matrices, and finds power-law-exponent-based metrics rank-correlate with quality better than norm-based ones.
review: draft
---

## What it shows

- On four pretrained model series — VGG (6 models), ResNet (5) and DenseNet (4) trained on ImageNet, and ResNet-1K (19) trained on ImageNet-1K — regressing the reported Top1 error on the four quality metrics of the weight matrices (log Frobenius norm, log spectral norm, weighted power-law exponent, log alpha-norm), the power-law-based metrics give the best fits on the larger, more complex ResNet series, while the log spectral norm is best on the smaller, simpler VGG and DenseNet series: on the ResNet-1K series the weighted exponent has RMSE 1.8 against 2.4 for the log Frobenius norm, with a Kendall-$\tau$ of $-0.89$ against $-0.79$ (Table 1, Section 2.2).
- Across a broader corpus of 108 pretrained models on 5 vision datasets and 17 architectures, the power-law-based metrics are somewhat better on $R^2$ and much better on RMSE, but the fits range from good to uncorrelated across model series (Table 3, Section 2.4).

> [!notation]
> - $\hat{\alpha}$ — the weighted power-law exponent: each layer's fitted exponent times the log of that layer's largest singular value, averaged over the layers.
> - $\tau$ — Kendall's rank correlation between the metric and the reported test accuracy.
> - $\alpha$ — the power-law exponent of a weight spectrum, as in [[Power-law exponent of a weight spectrum]].
- The paper states the working assumption behind this, attributed to the Heavy-Tailed Self-Regularization program, as the claim that "previous work observed that smaller exponents $\alpha$ correspond to more implicit self-regularization and better generalization" (Section 2.1).
- Under-trained models behave anomalously on norm-based metrics — rank collapse or small norms that a naive reading would call "smaller is better" — while the power-law-based metrics keep behaving consistently (Section 2.3).

## Limits

- The correlations are across models that differ in architecture, data and training recipe at once; the paper reports no controlled experiment separating the spectral metric from any of the training decisions that produced it. The regression quality varies strongly across model series and datasets ("fits of varying quality, ranging from remarkably good to completely uncorrelated", the supplementary figures).
- The causal claim that the power-law exponent causes the quality, or measures it rather than the training recipe, is not tested; the paper's own discussion calls for exactly that.
