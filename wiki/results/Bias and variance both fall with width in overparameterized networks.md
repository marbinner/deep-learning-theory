---
type: result
summary: In fully connected networks trained on image classification and a regression task, both the squared bias and the variance of the prediction decrease as the width grows.
rigor: empirical
provenance: published
source: "[[neal2019modern]]"
locator: "Section 4, Figures 1 and 3"
assumes: ["[[MNIST]]", "[[SVHN]]", "[[CIFAR-10]]", "[[Stochastic gradient descent with momentum]]", "[[PyTorch default initialization]]"]
unreported: [objective]
review: draft
---

In fully connected networks with one hidden layer, trained on MNIST, SVHN, CIFAR10 and a sinusoid regression task, and on a 100-example subset of MNIST with the step size tuned for each width, both the [[Bias and variance of a predictor|squared bias and the variance]] of the prediction decrease as the width of the hidden layer grows, over the widths studied. The same decreasing variance trend appears in controls with batch gradient descent and LBFGS. The source reads this as evidence against the classical reading of the bias-variance decomposition as a trade-off in which a lower bias must be paid for with a higher variance.

```quote
Our main finding is that, for all tasks that we study, bias and variance both decrease as we scale network width. [...]

We find a clear decreasing trend in variance with width of the network in the full data MNIST setting (Fig. 1). [...] We also see the same trend with CIFAR10 (Section B.1) and SVHN (Section B.2). [...]

In this small data setting, somewhat surprisingly, we still see that both bias and variance decrease with width (Fig. 3(a)). [...]

To see how dependent this phenomenon is on SGD, we also run these experiments using batch gradient descent and PyTorch’s version of LBFGS. Interestingly, we find a decreasing variance trend with those optimizers as well.
```

## Method

Bias and variance are estimated as in the source. The networks start from the [[PyTorch default initialization]], whose weight variance scales inversely with the width, and are trained with [[Stochastic gradient descent with momentum]] at a momentum of 0.9. For each width, the training set is resampled by bootstrap to form 50 replicate training sets, and 50 networks are trained, one on each. The average over inputs in the definitions is replaced by an average over the test set, and the labels are used in place of the unknown conditional mean, which assumes noiseless labels. The variance is further split by the law of total variance into a part due to the sampling of the training set and a part due to optimization randomness such as the initialization, using 10 seeds for the outer and 10 for the inner expectation. Confidence intervals are 99% bootstrap intervals. The widths, step sizes, numbers of epochs and datasets are listed in Section 4 and Appendix B of the source. In the small data setting the step size of each network size is tuned on a validation set; with one step size for every width the source does not see a monotonically decreasing bias (Section B.5).

## Remarks

- The result is empirical and concerns the widths, architectures and tasks that were studied. It is not a theorem that variance always falls with width.
- The finding concerns width, not depth: the source reports that the variance trend differs when the depth is varied (Appendix C).
- The identity of [[Bias-variance decomposition of the squared test error]] continues to hold; what the finding is evidence against is the additional claim that the variance term must rise with capacity. [[adlam2020understanding]] show in random feature regression that the bias is non-increasing in the width while the individual variance terms of their decomposition are non-monotone and can diverge at the interpolation boundary.
- The source writes the predictor as `h_\theta(x)` and the two terms as `\mathcal{E}_{bias}` and `\mathcal{E}_{variance}`; they are $\hat f$ and the squared bias and variance here.
