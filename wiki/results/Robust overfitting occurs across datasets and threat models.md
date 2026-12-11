---
type: result
summary: On SVHN, CIFAR-10, CIFAR-100 and ImageNet, adversarial training ends with a higher robust test error than its best checkpoint, for both l-infinity and l-2 perturbations.
rigor: empirical
provenance: published
source: "[[rice2020overfitting]]"
locator: "Section 3.1 and Table 1"
shows: ["[[Robust overfitting (definition)]]"]
assumes: ["[[SVHN]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[ImageNet]]", "[[Adversarial training]]", "[[Projected gradient descent adversary]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
review: draft
---

Take the [[SVHN]], [[CIFAR-10]], [[CIFAR-100]] and [[ImageNet]] image classification datasets, and train a convolutional network by [[adversarial training]] against a [[projected gradient descent adversary]], in the source's standard configuration, for an $\ell_\infty$ perturbation of radius 8 on the 0-to-255 pixel scale (4 on ImageNet), or for an $\ell_2$ perturbation of radius 128 on that scale (76 on ImageNet). The source reports that in every one of these eight runs the robust test error of the model at the end of training is higher than the lowest robust test error reached at a checkpoint during training. The gap between the final and the best robust test error is 8.2 and 2.7 percentage points on CIFAR-10, 6.6 and 1.2 on SVHN, 6.7 and 5.7 on CIFAR-100, and 22.8 and 31.8 on ImageNet, for the $\ell_\infty$ and the $\ell_2$ perturbation respectively. The source describes this as a general property of the adversarial training formulation rather than a property of one dataset or one threat model.

```quote
We find that robust overfitting occurs across a variety of datasets, algorithmic approaches, and perturbation threat models, indicating that it is a general property of the adversarial training formulation and not specific to a particular problem, as can be seen in Table 1 for $\ell_{\infty}$ and $\ell_{2}$ perturbations on SVHN, CIFAR-10, CIFAR-100, and ImageNet. [...] We consistently find that there is a significant gap between the best robust test performance during training and the final robust test performance at the end of training, observing an increase of 8.2% robust error for CIFAR-10 and 22.8% robust error for ImageNet against an $\ell_{\infty}$ adversary, to highlight a few.
```

## Method

The final robust test error is the mean over the last five epochs of training, with the standard deviation that the table reports; the best robust test error is the lowest value over all checkpoints of the run. Robust errors are measured against the same kind of adversary that was used in training, with ten steps of size 2/255 for the $\ell_\infty$ adversary on SVHN, CIFAR-10 and CIFAR-100 and ten steps of size 15/255 for the $\ell_2$ adversary there; the ImageNet runs continue training from publicly released checkpoints and evaluate with the adversaries of the source of those checkpoints. The networks are pre-activation ResNet18s, except for a Wide ResNet with depth 28 and width factor 10 on CIFAR-10 with the $\ell_\infty$ adversary and a ResNet50 on ImageNet. Training is with stochastic gradient descent, batch size 128, weight decay $5 \cdot 10^{-4}$, and a learning rate of 0.1 on CIFAR-10 and CIFAR-100 and 0.01 on SVHN, divided by 10 at epochs 100 and 150.

## Remarks

- The source writes the robust error of the final model with its standard deviation over the last five epochs, and the best robust error without one.
- The source writes every radius as a fraction of the pixel range, as `8/255` and `128/255`; this note writes the same numbers on the 0-to-255 pixel scale, where that fraction is the radius.
- The source attributes the gap to robust overfitting, which its convergence curves show as a rise of the robust test error after the first learning-rate decay on CIFAR-10 and CIFAR-100 and before it on SVHN. Table 1 alone gives the best and final values; the curves are in the source's Appendix A.
- The source does not name the loss function, and this note therefore leaves the objective unreported; it reports the initialization of the fast gradient sign experiments only, not of the runs in this table.