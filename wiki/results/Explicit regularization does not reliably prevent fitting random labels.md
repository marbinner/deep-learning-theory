---
type: result
summary: Weight decay and data augmentation do not stop standard networks from fitting random labels, and the same networks still generalize on true labels with all explicit regularizers removed.
rigor: empirical
provenance: published
source: "[[zhang2017understanding]]"
locator: "Section 3 and Appendix E"
about: ["[[Memorization of random labels]]"]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
review: draft
---

Explicit regularization may improve generalization performance, but it is neither necessary nor by itself sufficient for controlling generalization error; and with weight decay at its default coefficient Inception and both multilayer perceptrons still fit random labels, while AlexNet with weight decay fails to converge.

- On CIFAR-10, Inception and both multilayer perceptrons still fit random labels with weight decay on: training accuracy is 100% for Inception, 100% for the three-layer network and 99.21% for the one-hidden-layer network. AlexNet with weight decay fails to converge on random labels.
- With data augmentation, Inception reaches 99.93% training accuracy on random labels with random cropping and 99.28% with the data augmentation of the paper, which includes random flipping and rotation up to 25 degrees; in these two runs a new randomly modified image is used in each epoch, and the paper reports the global average of the online accuracy at each mini-batch on the augmented samples. After changing the weight-decay factor from 0.95 to 0.999 and training for more epochs, the authors observe overfitting to random labels in both cases.
- On true labels, the networks generalize with all explicit regularizers removed. On CIFAR-10, Inception with neither data augmentation nor weight decay reaches 85.75% test accuracy, against 89.05% with both. On ImageNet, Inception V3 with no data augmentation, dropout or weight decay reaches 59.80% top-1 test accuracy, against 77.84% with all three.

```quote
Explicit regularization may improve generalization performance, but is neither necessary nor by itself sufficient for controlling generalization error. [...] As the bottom rows of Table 2 in the appendix show, even with dropout and weight decay, InceptionV3 is still able to fit the random training set extremely well if not perfectly. Although not shown explicitly, on CIFAR10, both Inception and MLPs still fit perfectly the random training set with weight decay turned on. However, AlexNet with weight decay turned on fails to converge on random labels.
```

## Method

The CIFAR-10 experiments toggle random cropping and weight decay for Inception, AlexNet, a three-layer 512-unit multilayer perceptron and a one-hidden-layer 512-unit one, and compare the resulting training and test accuracy with and without random labels. The ImageNet experiment toggles data augmentation, dropout and weight decay for Inception V3. The exact configurations and accuracies are in Table 1 for CIFAR-10 and Table 2 in Appendix B for ImageNet; the random-label runs with regularizers are in Table 4 in Appendix E.

## Remarks

- The paper reports that tuned regularizers improve test accuracy and that the networks continue to generalize after all explicit regularizers are removed. It does not claim that regularization is useless.
- [[Regularization can slow memorization without hurting clean accuracy]] reports a complementary finding: regularizers can slow the rate at which random labels are fitted while the best clean validation accuracy stays roughly the same.