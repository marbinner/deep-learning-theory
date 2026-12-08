---
type: result
summary: In fully connected networks trained on image classification and a regression task, both the squared bias and the variance of the prediction decrease as the width grows.
rigor: empirical
provenance: published
source: "[[neal2019modern]]"
locator: "Section 4 and Figures 1 and 3"
review: draft
---

In fully connected networks with one hidden layer, trained on MNIST, SVHN, CIFAR10, a 100-example subset of MNIST and a sinusoid regression task, both the [[Bias and variance of a predictor|squared bias and the variance]] of the prediction decrease as the width of the hidden layer grows, over the widths studied. The same trend appears with SGD with momentum, and in controls with batch gradient descent and LBFGS. This contradicts the classical reading of the bias-variance decomposition as a trade-off in which a lower bias must be paid for with a higher variance.

## Method

Bias and variance are estimated as in the source. For each width, the training set is resampled by bootstrap to form 50 replicate training sets, and 50 networks are trained, one on each. The average over inputs in the definitions is replaced by an average over the test set, and the labels are used in place of the unknown conditional mean, which assumes noiseless labels. The variance is further split by the law of total variance into a part due to the sampling of the training set and a part due to optimization randomness such as the initialization, using 10 seeds for the outer and 10 for the inner expectation. Confidence intervals are 99% bootstrap intervals. The widths, step sizes, numbers of epochs and datasets are listed in Section 4 and Appendix B of the source.

## Remarks

- The result is empirical and concerns the widths, architectures and tasks that were studied. It is not a theorem that variance always falls with width.
- The finding concerns width, not depth: the source reports that the variance trend differs when the depth is varied (Appendix C).
- The identity of [[Bias-variance decomposition of the squared test error]] continues to hold; what the finding rules out is the additional claim that the variance term must rise with capacity. [[adlam2020understanding]] show in random feature regression how the total variance can be non-monotone while the bias is non-increasing.
- The source writes the predictor as `h_\theta(x)` and the two terms as `\mathcal{E}_{bias}` and `\mathcal{E}_{variance}`; they are $\hat f$ and the squared bias and variance here.
