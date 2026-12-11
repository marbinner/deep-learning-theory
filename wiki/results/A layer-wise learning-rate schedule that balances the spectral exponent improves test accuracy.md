---
type: result
summary: "Training VGG, ResNet and WideResNet on CIFAR-10, CIFAR-100 or SVHN with a per-layer learning-rate schedule that drives each layer's Hill-estimated spectral exponent toward a common value beats tuned SGD baselines on test accuracy."
rigor: empirical
provenance: published
source: "[[zhou2023temperature]]"
locator: "Section 4.2, Figure 3"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[SVHN]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization, regime]
shows: ["[[Heavy-tailed self-regularization]]"]
quantity: ["[[PL Alpha Hill, the Hill-estimated power-law exponent of a weight spectrum]]"]
frameworks: ["[[Random matrix theory]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Heavy-tailed self-regularization]]"]
review: draft
---

Train a [[Convolutional networks|convolutional network]] — VGG16, VGG19, ResNet18, ResNet34, WideResNet16-8 or WideResNet28-6 — on [[CIFAR-10]], [[CIFAR-100]], [[SVHN]] or Tiny-ImageNet with [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]], and at every epoch assign each layer a learning rate linear in its [[PL Alpha Hill, the Hill-estimated power-law exponent of a weight spectrum|Hill-estimated power-law exponent]], estimated with the Hill estimator, so that layers with a large exponent (read as undertrained) get a larger rate and layers with a small one a smaller rate, all within a factor of the base schedule: the test accuracy beats the tuned cosine-annealing baseline in every setting and beats spectral-norm regularization in almost all of them — the exceptions the source names are VGG19 and ResNet34 on CIFAR-100 (Figure 3) — and on ResNet18 and ResNet34 on CIFAR-100 it beats SGDR, SGDP, Lookahead and [[LARS]], the best-performing configuration in that comparison being TempBalance combined with SGDP (Section 4.2, Figures 3 and 4 of the source). Tiny-ImageNet, the fourth dataset of the source, has no note of this wiki, so it is named here but not listed in `assumes`.

```quote
From Figure 3, we see that TempBalance outperforms the CAL baseline in all settings. In almost all cases, it performs better than SNR baseline. When TempBalance does not outperform SNR, combining SNR with TempBalance leads to better test accuracy.
```

## Method

At the start of every epoch the weight matrix of each layer is histogrammed into its eigenvalues, the exponent of the tail is estimated with the Hill estimator on the largest half of them, and the per-layer learning rates are a linear map of those exponents onto an interval around the base schedule whose endpoints are two scaling factors of the base rate, the usual choice being the factors written `(0.5, 1.5)` (Section 3 of the source). Training is SGD with momentum 0.9 and weight decay $5\times10^{-4}$, five seeds per setting, and the baselines are grid-searched over their learning rates and regularization coefficients (Section 4.1). The datasets, the architectures and the algorithm and the optimizer are conditions the source states; the exact initialization and the schedule hyperparameters are listed as unreported: the source does not report a weight initialization at all, and its appendix reports the schedule hyperparameters — the initial learning rate and the scaling factors — without recording them as conditions.

## Remarks

- This is the one result in the heavy-tailed self-regularization program that uses the exponent causally: the exponent is not only correlated with quality, training toward a balanced one improves it. But the gain is measured against baselines that do not include a per-layer schedule fitted to the same accuracy target without the exponent, so how much of it comes from the spectral metric rather than from per-layer learning rates in general is left open. The source's ablation (Section 4.3, Figure 7) compares the exponent against other layer-wise metrics of the same program — spectral norm and the weighted exponent — and finds it the best of them, which is evidence for the metric within the program but not against per-layer schedules that do not use any metric.
- The Hill estimator is chosen for robustness, "not the best estimator for fine-scale diagnostics" (Section 3), and the schedule is scale-free in the exponent by construction: any linear rescaling of the exponents leaves the learning rates unchanged. For this training problem the source says the absolute numerical value of the exponent is less important, since the optimal exponent differs between estimators, and what matters most is the layer-wise quality ranked by the exponent; the method relies on the relative differences and the ranking rather than on the absolute values (Section 2, Figure 1).
- The motivating analysis — that a layer with a larger Hill-estimated exponent is relatively undertrained and one with a smaller exponent relatively overtrained, so that a per-layer rate balances the layers — is heuristical in the source; no theorem connects the exponent to the generalization error, and the source's own claim is that the metric "helps layers achieve temperature balance" rather than that it minimizes anything.
