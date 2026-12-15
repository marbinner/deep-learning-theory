---
type: result
summary: On MNIST with LeNet and on CIFAR-10 with a WideResNet-16-4, a last-layer Laplace approximation is the best calibrated method in terms of ECE in distribution and is competitive with a deep ensemble of five networks under distribution shift.
rigor: empirical
provenance: published
source: "[[daxberger2021laplace]]"
locator: "Section 4.2 and Figure 6"
assumes: ["[[Last-layer Laplace approximation]]", "[[Maximum a posteriori estimate]]", "[[Cross-entropy loss]]"]
unreported: [data, target, initialization, regime]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
uses: ["[[Expected calibration error]]"]
about: ["[[Bayesian deep learning]]"]
review: draft
---

On MNIST, with a LeNet, and on CIFAR-10, with a WideResNet-16-4, a last-layer Laplace approximation is the best calibrated of the methods compared in terms of the expected calibration error on in-distribution data, while retaining the accuracy of the maximum a posteriori network it is fitted to, unlike VB and CSGHMC; under the distribution shift of Rotated-MNIST and of Corrupted-CIFAR-10 all the Bayesian methods improve on that network significantly, and every Laplace variant is competitive with a deep ensemble of five independently trained networks, the most robust variant achieving the best results at the cost of slightly worse in-distribution calibration. Both variants of the source are last-layer: the default is a post-hoc Kronecker-factored last-layer approximation, and the most robust one is the last-layer variant with a full empirical Fisher Hessian and the probit predictive.

```quote
(a) On in-distribution data, LA is the best-calibrated method in terms of ECE, while also retaining the accuracy of MAP (unlike VB and CSGHMC). [...] (b,c) On corrupted data, all Bayesian methods improve upon MAP significantly. Even though post-hoc, all LAs achieve competitive results, even to DE. In particular, LA* achieves the best results, at the expense of slightly worse in-distribution calibration
```

## Method

The measurement is on the two datasets and the two architectures of the source's calibration experiment: expected calibration error and negative log likelihood, on the standard test sets in distribution and against shift intensity on Rotated-MNIST and Corrupted-CIFAR-10, for the two Laplace variants of the source against the maximum a posteriori network, a deep ensemble of five networks trained independently, mean-field variational inference with the flipout estimator and cyclical stochastic-gradient Hamiltonian Monte Carlo. The networks are trained with weight decay, which the source identifies with a centred Gaussian prior and the usual loss of a classification network with a categorical likelihood. The default variant is the post-hoc Kronecker-factored last-layer Laplace approximation under a generalized Gauss-Newton approximation to the Hessian; the other is the last-layer variant with a full empirical Fisher Hessian and the probit predictive.

The cost of each method is measured beside it: the wall-clock times of training and of prediction relative to the maximum a posteriori network, where a deep ensemble, mean-field variational inference and stochastic gradient Hamiltonian Monte Carlo are between two and five times more expensive than that network and the Laplace approximation incurs only a negligible overhead on top of its costs.

## Remarks

- This is a comparison on the datasets and at the sizes of the source, and not a statement about every network. The source states no bound on the calibration error of the approximation.
- The trade-off it reports between in-distribution and out-of-distribution calibration is between its own two variants, and not between the Laplace approximation and a maximum a posteriori network.
- A second experiment of the source measures the same quantities on five datasets of the WILDS benchmark with DenseNet-121, [[DistilBERT]] and ResNet-18 backbones, on pre-trained models, against temperature scaling and deep ensembles built from the models the benchmark provides; it reports the Laplace approximation significantly better calibrated than the pre-trained network and competitive with temperature scaling and with the ensembles, especially on the out-of-distribution splits (Section 4.3 and Figure 8).
- The regimes of [[number of features much larger than the input dimension]] and of [[number of samples much larger than the input dimension]] are conditions on the sizes of a random features regression problem, and not on the benchmarks of this note: the two are compared in [[credible ball can be much wider than the risk]].
