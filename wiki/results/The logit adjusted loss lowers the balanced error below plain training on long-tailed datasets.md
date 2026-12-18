---
type: result
summary: On four long-tailed image datasets, the logit adjusted loss lowers the test balanced error below plain training and below the weight-normalisation and margin-loss baselines.
rigor: empirical
provenance: published
source: "[[menon2021longtail]]"
locator: "Section 6.2, Table 3 and Table 4"
about: ["[[Learning under class imbalance]]"]
uses: ["[[Logit-adjusted cross-entropy (definition)]]"]
architectures: ["[[Convolutional networks]]"]
assumes: ["[[Long-tailed versions of CIFAR-10, CIFAR-100, ImageNet and iNaturalist]]", "[[Cross-entropy loss]]", "[[Logit-adjusted cross-entropy (definition)]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [target, initialization, regime]
review: draft
---

[[menon2021longtail]] train ResNets with cross-entropy and with its imbalanced variants on long-tailed versions of four image-classification datasets and compare the test balanced error (Table 3 of the source, five trials; lower is better):

| Method | CIFAR-10-LT | CIFAR-100-LT | ImageNet-LT | iNaturalist |
|---|---|---|---|---|
| plain training | 27.16 | 61.64 | 53.11 | 38.66 |
| weight normalisation ($\tau=1$) | 24.02 | 58.89 | 52.00 | 48.05 |
| adaptive margin loss | 26.65 | 60.40 | 52.15 | 35.42 |
| equalised margin loss | 26.02 | 57.26 | 54.02 | 38.37 |
| post-hoc logit adjustment ($\tau=1$) | 22.60 | 58.24 | 49.66 | 33.98 |
| logit adjusted loss ($\tau=1$) | **22.33** | **56.11** | **48.89** | 33.64 |
| post-hoc logit adjustment ($\tau^{\star}$) | 19.08 | 57.90 | 49.56 | 33.80 |
| weight normalisation ($\tau^{\star}$) | 21.50 | 58.76 | 49.37 | 34.10 |

The table holds all eight rows of the source's Table 3. In it the logit adjusted loss has the lowest balanced error on every dataset except CIFAR-10-LT, where the post-hoc logit adjustment tuned to its best value $\tau^{\star}$ (19.08) and the weight normalisation tuned to $\tau^{\star}$ (21.50) are below it; on CIFAR-100-LT the equalised margin loss (57.26) is below the post-hoc logit adjustment at $\tau=1$ (58.24). The source describes the comparison as its logit adjustment techniques consistently outperforming existing methods, and the loss correction techniques as generally outperformed by the logit adjusted softmax cross-entropy (its example: a 6% relative reduction on iNaturalist); in Table 3 the logit adjusted loss is 22.33 against 27.16 for plain training on CIFAR-10-LT. The source adds that, at the untuned $\tau=1$ it runs, its post-hoc logit adjustment and its logit adjusted loss perform similarly, with a slight advantage to the loss version. The per-class errors of Figure 4 of the source show that plain training displays a strong bias towards dominant classes and that the logit adjusted softmax loss achieves significant gains on rare classes. Table 4 of the source reports that on iNaturalist with a ResNet-152 backbone and longer training (200 epochs) the logit adjusted loss improves on plain training (30.12 against 34.38) and on the tuned weight normalisation (30.34), though in that column the adaptive margin loss (29.46), the tuned post-hoc logit adjustment (29.74) and the combination of the logit adjusted loss with the adaptive margin of Cao et al. (2019) (28.02) are lower; the source's summary of the table is that logit adjustment remains superior to existing approaches. The same table reports that combining the logit adjusted loss with the adaptive margin improves iNaturalist further — to 31.56 with a ResNet-50 at 90 epochs, 29.22 with a ResNet-152 at 90 epochs and 28.02 with a ResNet-152 at 200 epochs — while on ImageNet-LT that combination (51.25 with a ResNet-50, 50.46 with a ResNet-152) is worse than the logit adjusted loss alone (48.89, 47.86).

```quote
Results and analysis. Table 3 summarises our results, which demonstrate our proposed logit adjustment techniques consistently outperform existing methods. [...] while weight normalisation offers gains over ERM, these are improved significantly by post-hoc logit adjustment (e.g., 8% relative reduction on CIFAR-10). Similarly loss correction techniques are generally outperformed by our logit adjusted softmax cross-entropy (e.g., 6% relative reduction on iNaturalist). [...] While our logit adjustment techniques perform similarly, there is a slight advantage to the loss function version.
```

## Method

The datasets are the long-tailed versions of CIFAR-10 and CIFAR-100 built by downsampling examples per label following the exponential profile, with an imbalance ratio of 100 between the most and the least frequent class; ImageNet-LT is the long-tailed version of ImageNet produced by Liu et al. (2019), and iNaturalist 2018 is used as collected, its class sizes already long-tailed; the source attaches no citation to its long-tailed construction. The models are a ResNet-32 for the CIFAR datasets and a ResNet-50 for ImageNet and iNaturalist, trained with stochastic gradient descent with momentum (Appendix D of the source). The baselines are plain empirical risk minimization, post-hoc weight normalisation with $\nu_y$ the weight norm, and the adaptive-margin and equalised-margin losses, with the numbers of the respective papers where possible. The measured quantity is the test balanced error averaged over five trials.

## Remarks

- The numbers of the table above are test balanced errors on the four stated datasets with a ResNet-32 (CIFAR) and a ResNet-50 (ImageNet, iNaturalist); Table 4 of the source adds a ResNet-152, with 90 or 200 epochs. Its Theorem 1 gives the logit adjusted loss consistency for the balanced error as a sufficient condition on the minimizer of the expected loss, which the source links to the observed ordering (its Section 6.1 verifies it on a synthetic task); the combination with the adaptive margin of Cao et al. (2019) it also reports the source calls nominally heuristic.
- The weight-normalisation row uses the weight norm $\nu_y = \lVert w_y \rVert$; the source shows in its Section 2 that this assumption fails under Adam, whose weight norms are anti-correlated or independent of class frequency.

> [!notation]
> - $\nu_y$ — the quantity the weight-normalisation baselines divide the score of class $y$ by: the weight norm $\lVert w_y \rVert$ of its classifier row, or its class frequency; the source writes it `$\nu_{y}$`.
- The rows for the adaptive loss mix the source's own runs with numbers quoted from Cao et al. (2019) on three of the four datasets, and the weight-normalisation rows quote Kang et al. (2020), as the caption of Table 3 marks; the equalised-margin row is the source's own runs.
