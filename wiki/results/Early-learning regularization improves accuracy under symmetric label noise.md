---
type: result
summary: On CIFAR-10 and CIFAR-100 with symmetric label noise from 20% to 80%, a ResNet-34 trained with early-learning regularization reaches higher test accuracy than cross-entropy training and than the robust-loss methods it is compared with.
rigor: empirical
provenance: published
source: "[[liu2020early]]"
locator: "Section 6, Table 1"
architectures: ["[[Convolutional networks]]"]
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[Uniform label noise]]", "[[Early-learning regularization]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization]
about: ["[[Learning with noisy labels]]"]
quantity: ["[[Classification error]]"]
review: draft
---

On CIFAR-10 and CIFAR-100, with a fraction of the training labels replaced by labels drawn uniformly from the other classes, a ResNet-34 trained with [[Early-learning regularization|early-learning regularization]] reaches higher test accuracy on the clean test set than the same network trained with the [[cross-entropy loss]], and higher than the robust-loss and loss-correction methods that the source compares with, at every level of symmetric noise from 20% to 80%. At the 80% noise level the test accuracy is 73.86% on CIFAR-10 against 53.82% for cross-entropy, and 29.78% on CIFAR-100 against 18.10%; at 60% it is 86.12% against 74.14% and 59.28% against 37.41%; at 20% it is 91.16% against 86.98% and 74.21% against 58.72% (Table 1 of [[liu2020early]]).

```quote
Table 1 evaluates the performance of ELR on CIFAR-10 and CIFAR-100 with different levels of symmetric and asymmetric label noise. We compare to the best performing methods that only modify the training loss. All techniques use the same architecture (ResNet34), batch size, and training procedure. ELR consistently outperforms the rest by a significant margin.
```

## Method

The datasets are [[CIFAR-10]] and [[CIFAR-100]], each split into 45,000 training, 5,000 validation and 10,000 test images of $32 \times 32$ pixels (Appendix G.1 of the source). The architecture is a ResNet-34, trained by [[stochastic gradient descent with momentum]] at momentum $0.9$, with weight decay $0.001$ and batch size $128$, for 120 epochs on CIFAR-10 and 150 on CIFAR-100, from an initial learning rate of $0.02$ reduced by a factor of 100 after 40 and 80 epochs on CIFAR-10 and after 80 and 120 epochs on CIFAR-100; the training images are normalized, randomly cropped and randomly flipped (Appendix G.2 and G.3).

The noise is symmetric: each training label is replaced independently with the given probability by a label drawn uniformly from the other classes, and the test set stays clean (Section 5). The [[early-learning regularization]] objective of Eq. (7) is minimized with the target of each example set to a running average of the model's earlier predictions, $\tau_i(k) = \beta \tau_i(k-1) + (1-\beta) q_i(k)$ (Section 4.3). The source selects $\beta = 0.7$ and $\lambda = 3$ for symmetric noise and $\beta = 0.9$ and $\lambda = 7$ for CIFAR-100 by a grid search on the validation set (Appendix G.4). The accuracy in Table 1 is the mean over five noise realizations, with its standard deviation. The source does not report how the weights are initialized.

## Remarks

- **What the comparison is.** The other methods in Table 1 are the best-performing methods that only modify the training loss, and all of them use the same architecture, batch size and training procedure (Section 6). The source says that the bootstrap and SL methods were reimplemented and that the numbers of the other methods in Table 1 are taken from one paper, [56]; for Table 2, where sample selection and data augmentation are added, the other methods report the highest accuracy observed on the validation set during training while ELR+ is evaluated on a separate held-out test set, so those numbers may not be fully comparable.
- **What the finding does not show.** It is a comparison of test accuracy at the noise levels and on the two datasets of Table 1. The paper does not prove that ELR is [[Noise tolerance of a loss function|noise tolerant]] in the sense in which it defines the term for a loss function, and it does not prove that the improvement holds at a noise level or on a dataset outside that table.
- **The memorization.** The source reports in Figure 1 that with cross-entropy the network first predicts the true labels of many wrongly labelled examples and later predicts the wrong labels, and that with ELR it does not memorize them; that figure is on CIFAR-10 with 40% symmetric noise and is not a table of accuracies.
