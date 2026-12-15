---
type: result
summary: Trained image classifiers show a falling within-class to between-class variance ratio on their training set but not on the test set.
rigor: empirical
provenance: published
source: "[[hui2022limitations]]"
locator: "Section 3 and Figures 2–3"
uses: ["[[The four properties of neural collapse]]"]
review: draft
---

Train ResNet18 and DenseNet201 on MNIST, FashionMNIST, CIFAR10 and SVHN, ResNet50 and DenseNet201 on STL10, and VGG11 on all five, past the point of zero training error and close to zero training loss. Measured over training, the ratio of the within-class to the between-class variance of the last-layer features appears to fall towards zero on the training set in most settings — it does not on CIFAR10, SVHN and STL10 — but stays bounded away from zero on the test set. The gap remains whether the test class means are taken from the test set or from a clustering of the test features.

```quote
In Figure 3, we train a single model (ResNet-18 on CIFAR-10) and measure TrainVariance, WeakTestVariance, and StrongTestVariance as a function of train time $t$. [...] In particular, there is a “generalization gap” in the Train vs. Test Variances: the TrainVariance appears to converge to 0 as $t\to\infty$, while TestVariance (both weak and strong) do not. [...] In Figure 2, we train different models on various datasets and measure TrainVariance and StrongTestVariance as a function of train time $t$. [...] We see Strong Test Collapse does not occur on all settings, and has a large gap with Train Collapse. [...] test set does not collapse to negligible value in any setting.
```

## Method

The networks are trained from scratch with SGD, momentum $0.9$, batch size 128 and cross-entropy, for 80,000 iterations, with cosine annealing of the learning rate and no data augmentation. SVHN is subsampled to 4600 training examples per class; the other datasets follow their standard split. The degree of collapse is the average squared distance of a feature from its class mean, divided by the average squared distance between class means and the global mean. For the training set the class means are the training class means; for the strong test measure they are the test class means, and for the weak measure they are the centres found by $k$-means on the test features. The paper reports the ratios as functions of training time, and the comparison of their final values.

## Remarks

The definitions of collapse in the paper are limits as training time tends to infinity; the measurements are at a finite number of iterations, which the authors note. The paper also reports that the training-set ratio is not close to zero in every setting, for example on CIFAR10, SVHN and STL10. The result concerns variability collapse only, the first of the four properties; it does not measure the simplex-ETF, self-duality or nearest-class-center properties on the test set.
