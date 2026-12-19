---
type: result
summary: Across seven image-classification datasets and three convolutional architectures, last-layer features and classifiers approach the four neural-collapse properties during the terminal phase of training.
rigor: empirical
provenance: published
source: "[[papyan2020prevalence]]"
locator: "Sections 2–4 and Figures 2–7"
assumes: ["[[Balanced class sizes]]", "[[MNIST]]", "[[Fashion-MNIST]]", "[[SVHN]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[ImageNet]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Convolutional networks]]"]
uses: ["[[The four properties of neural collapse]]"]
about: ["[[Neural collapse under end-to-end training]]"]
review: draft
---

In VGG, ResNet and DenseNet classifiers trained on MNIST, FashionMNIST, SVHN, CIFAR10, CIFAR100, STL10 and ImageNet, the last-layer features and classifier approach the four properties of [[The four properties of neural collapse|neural collapse]] once training error has reached zero and training continues. The class-mean norms and the classifier-row norms become equal, the pairwise cosines of the centred class means approach $-1/(C-1)$, the classifier approaches the centred class means up to scale, the ratio of within-class to between-class covariance falls, and the classifier's decisions increasingly agree with the nearest class center.

## Method

The authors train 480 models: three architectures on each of seven datasets, with a sweep over learning rates. MNIST, SVHN and ImageNet are subsampled to 5000, 4600 and 600 examples per class; the other datasets are balanced as distributed. Training uses stochastic gradient descent with momentum $0.9$, weight decay $10^{-4}$ on ImageNet and $5\times10^{-4}$ on the others, no data augmentation, 300 epochs on ImageNet and 350 elsewhere, with the learning rate annealed twice. The terminal phase is taken to begin when training accuracy reaches 99.6% on ImageNet and 99.9% on the other datasets. At snapshots through training the authors compute the class means and the global mean of the training features, the within-class and between-class covariances, the norms and pairwise cosines of the class means and classifier rows, and the disagreement between the network classifier and the nearest-class-center rule on the test set.

## Remarks

The result is a measurement, not a theorem: it does not say that every architecture or dataset shows the pattern, and it does not derive the pattern from the training objective. The paper reports the four properties as trends over training, not as exact limits. [[zhu2021geometric]] later report the same pattern with ResNet18 on MNIST and CIFAR10 under three optimization algorithms.

- On [[Neural collapse under end-to-end training]]: Across VGG, ResNet and DenseNet classifiers trained end-to-end by SGD with momentum on seven datasets, the first property of the open problem — within-class variability vanishing relative to the separation of class means — appears together with the other three properties once the training error reaches zero and training continues, as a trend over snapshots and not as an exact limit. The paper reports the properties as a continuing process of training, not as a statement about which training procedures drive the collapse; that connection is this wiki's reading of the measurement. The measurement covers only the architectures, datasets and optimizer tried.
