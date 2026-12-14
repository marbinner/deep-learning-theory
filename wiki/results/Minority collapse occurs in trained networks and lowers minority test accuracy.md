---
type: result
summary: In VGG and ResNet training on FashionMNIST and CIFAR10, the minority classifiers become parallel at a finite imbalance ratio and minority test accuracy falls.
rigor: empirical
provenance: published
source: "[[fang2021exploring]]"
locator: "Section 4.3 and Figures 4–5"
architectures: ["[[Convolutional networks]]"]
uses: ["[[Minority classifiers collapse to a single vector when the imbalance ratio is large]]"]
review: draft
---

Train VGG11 and ResNet18 on FashionMNIST, and VGG13 and ResNet18 on CIFAR10, with ten classes split into a majority group and a minority group, and with the minority classes subsampled so that the imbalance ratio is $\rho = n_{\mathrm{A}}/n_{\mathrm{B}}$. As $\rho$ grows, the average cosine of the angles between the minority classifier rows rises to one at a finite value of $\rho$; at large imbalance the norms of those rows are nearly equal; and test accuracy on the minority classes falls. The same pattern appears for the three splits with three, five and seven majority classes.

## Method

The majority classes keep all their training examples: 6000 per class on FashionMNIST and 5000 on CIFAR10. The minority classes are randomly subsampled to $n_{\mathrm{B}} = n_{\mathrm{A}}/\rho$ examples. Training uses the cross-entropy loss, SGD with momentum $0.9$, weight decay $5\times10^{-4}$, batch size 128 and 350 epochs, with the learning rate annealed by a factor of ten at one third and two thirds of training. The measured quantities are the average cosine between pairs of minority classifier rows, the ratio of the standard deviation to the mean of their norms, and test accuracy on the minority classes. The test-accuracy comparison contrasts $\rho=1$ with $\rho=1000$.

## Remarks

This is a measurement on the stated architectures and datasets; it confirms the pattern that the layer-peeled model predicts, but it does not prove that every imbalanced training run collapses. The authors report that when the minority classifiers have collapsed, the model predicts nearly equal probabilities for the minority classes, so its accuracy on those classes is close to chance; they also note that the phenomenon can be attributed to the norm constraints of the model, or equivalently to weight decay.
