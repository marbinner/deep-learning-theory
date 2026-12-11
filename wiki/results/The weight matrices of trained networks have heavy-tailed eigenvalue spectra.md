---
type: result
summary: "Across ImageNet and NLP layers of production-quality pretrained networks, the empirical spectral densities of the weight matrices are fit by power laws, and most fitted exponents lie between 2 and 4."
rigor: empirical
provenance: published
source: "[[martin2018implicit]]"
locator: "Section 4.4, Table 5 and Figure 12"
assumes: ["[[Production-scale networks trained on ImageNet or NLP tasks]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Heavy-tailed self-regularization]]"]
quantity: ["[[Power-law exponent of a weight spectrum]]"]
frameworks: ["[[Random matrix theory]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Heavy-tailed self-regularization]]"]
review: draft
---

For the twenty-four linear layers of large aspect ratio — the source's notation, the ratio of the layer's input to output units, is $Q$ and it is much greater than one — of the pre-trained ImageNet models distributed with pyTorch — among them VGG, ResNet, Inception, DenseNet and AlexNet — and of the eighty-two fully connected layers of AllenNLP models trained on natural language tasks — machine comprehension, constituency parsing, semantic role labeling, coreference resolution and named entity recognition models — the empirical spectral density of the normalized correlation matrix $\mathbf{X} = \frac{1}{N}\,\mathbf{W}^{\top}\mathbf{W}$ of the layer is fit by a power law or a truncated power law, with a $p$-value at most $0.05$ against exponential, stretch-exponential and log-normal alternatives. More than $80\%$ of all the layers have a fitted [[Power-law exponent of a weight spectrum|power-law exponent]] $\alpha$ in $[2, 4]$, and nearly all of the rest have $\alpha < 6$; the exceptions are the layers of InceptionV3, whose exponent is anomalously large because of a dip in its spectral density (Section 4.4 of the source).

> [!notation]
> - $Q$ — the aspect ratio of the layer's weight matrix, the ratio of its number of input units to its number of output units.

```quote
Overall, there are $24$ ImageNet layers with $Q\gg 1$, and $82$ AllenNet FC layers. More than $80\%$ of all the layers have $\alpha\in[2,4]$, and nearly all of the rest have $\alpha<6$. One of these, InceptionV3, was discussed above, precisely since it was unusual, leading to an anomalously large value of $\alpha$ due to the dip in its ESD.
```

## Method

For each layer the eigenvalues $\lambda_i$ of $\mathbf{X} = \frac{1}{N}\,\mathbf{W}^{\top}\mathbf{W}$ are histogrammed on a log-log scale and, where the histogram is linear, fitted with the Clauset–Shalizi–Newman maximum-likelihood estimator, as implemented in the `powerlaw` package, with the upper cutoff at the largest eigenvalue; a truncated power law, an exponential, a stretch-exponential and a log-normal are compared as alternatives and the best fit is reported (Table 5 of the source). The fitted exponents lie in $1.5 < \alpha \lesssim 3.5$ except for certain InceptionV3 layers, the range in which the estimator is known to perform well (Section 4.4). The architectures the page lists are the convolutional families the twenty-four ImageNet layers come from; the NLP layers are the linear layers of the AllenNLP text models for machine comprehension, constituency parsing, semantic role labeling, coreference resolution and named entity recognition, and the paper does not name their architectures. The source does not report the initialization, the loss, the optimizer or the batch size of the models it did not train itself, and lists them as unreported.

## Remarks

- The observation is of one snapshot per model: the weights as distributed, after training by someone else. It says nothing about how the spectrum got that way, and the source's own explanation — that training drives the layer through phases of decreasing implicit regularization — is tested separately, on a model the source retrains, in [[A trained network with a smaller batch size has a more heavy-tailed spectrum and a higher test accuracy]].
- The exponents near or above $3.5$ sit where the estimator is least reliable, and the fitted $\alpha$ of the moderately heavy-tailed universality class has large finite-size effects: the source's own figure of fitted against hypothesized exponents shows substantial deviations there (Section 3.2, Figure 6).
- The result is about the shape of the spectrum, not about a mechanism: a power-law fit of the spectral density is what [[Heavy-tailed self-regularization]] names as its signature, and the interpretation that the exponent measures implicit regularization is the source's reading of it, supported by the correlations reported in [[A smaller power-law exponent of the weight spectra tracks a higher test accuracy]].
