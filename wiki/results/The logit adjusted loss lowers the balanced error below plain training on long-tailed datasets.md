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

The logit adjusted loss has the lowest balanced error on every dataset of the table. On CIFAR-10-LT it improves on plain training by 4.83 points. The per-class errors of Figure 4 of the source show that plain training displays a strong bias towards dominant classes and that the logit adjusted softmax loss achieves significant gains on rare classes. Table 4 of the source reports that the logit adjusted loss remains the lowest balanced error on iNaturalist with a ResNet-152 backbone and longer training (30.12 against the plain training's 34.38 and the tuned weight normalisation's 30.34, at 200 epochs), and that combining the logit adjusted loss with the adaptive margin of Cao et al. (2019) improves iNaturalist further — to 31.56 with a ResNet-50 at 90 epochs, 29.22 with a ResNet-152 at 90 epochs and 28.02 with a ResNet-152 at 200 epochs — while on ImageNet-LT that combination (51.25 with a ResNet-50, 50.46 with a ResNet-152) is worse than the logit adjusted loss alone (48.89, 47.86).

## Method

The datasets are the long-tailed versions of CIFAR-10 and CIFAR-100 built by downsampling examples per label following the exponential profile, with an imbalance ratio of 100 between the most and the least frequent class; ImageNet-LT and iNaturalist are the long-tailed datasets of earlier work. The models are a ResNet-32 for the CIFAR datasets and a ResNet-50 for ImageNet and iNaturalist, trained with stochastic gradient descent with momentum (Appendix D of the source). The baselines are plain empirical risk minimization, post-hoc weight normalisation with $\nu_y$ the weight norm, and the adaptive-margin and equalised-margin losses, with the numbers of the respective papers where possible. The measured quantity is the test balanced error averaged over five trials.

## Remarks

- The numbers are test balanced errors on the four stated datasets and the two stated backbones; the source reports no other architectures. Its Theorem 1 gives the logit adjusted loss consistency for the balanced error, which the source links to the observed ordering (its Section 6.1 verifies it on a synthetic task), but no theory predicts the numbers of Table 3.
- The weight-normalisation row uses the weight norm $\nu_y = \lVert w_y \rVert$; the source shows in its Section 2 that this assumption fails under Adam, whose weight norms are anti-correlated or independent of class frequency.

> [!notation]
> - $\nu_y$ — the quantity the weight-normalisation baselines divide the score of class $y$ by: the weight norm $\lVert w_y \rVert$ of its classifier row, or its class frequency; the source writes it `$\nu_{y}$`.
- The rows for the adaptive and equalised losses mix the source's own runs with numbers quoted from Cao et al. (2019) and Kang et al. (2020), as the caption of Table 3 marks.
