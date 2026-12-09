---
type: result
summary: Standard image classifiers fit CIFAR-10 perfectly at every level of label corruption, and their test error rises gradually to chance as corruption increases.
rigor: empirical
provenance: published
source: "[[zhang2017understanding]]"
locator: "Section 2.1 and Figure 1"
about: ["[[Benign overfitting]]"]
shows: ["[[Memorization of random labels]]"]
assumes: ["[[CIFAR-10]]", "[[Uniform label noise]]", "[[No explicit regularization]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
review: draft
---

On CIFAR-10, the Inception network, AlexNet and a one-hidden-layer multilayer perceptron are trained after a fraction of the training labels is replaced, independently for each example, by a uniformly random class. At every fraction, from no corruption to complete random labels, the networks reach zero training error. The test error after convergence rises with the fraction of corrupted labels and approaches 90%, the error of random guessing on CIFAR-10, as the fraction tends to one. The curves are reported in Figure 1 of [[zhang2017understanding]].

Thus a perfect fit to partly corrupted labels is compatible with a test error well below chance: the harm from wrong labels grows steadily with their number. This is the empirical regularity that [[bartlett2020benign]] call benign overfitting and try to explain in linear regression.

## Method

The dataset is [[CIFAR-10]], with each image scaled, cut at its centre to 28 by 28 pixels and normalized on its own. The architectures are smaller versions of Inception and AlexNet and a multilayer perceptron with one hidden layer of width 512, all with ReLU activations. All are trained with [[stochastic gradient descent with momentum]], with a momentum parameter of 0.9 and a learning rate that starts at 0.1 for Inception and at 0.01 for the other two and is multiplied by 0.95 after every epoch, and with [[no explicit regularization]]: no weight decay, no dropout and no data augmentation (Appendix A of the source). The hyperparameters are those used for the uncorrupted data; the authors report that they did not tune them separately for each corruption level. The source does not say how the weights are initialized. For partially corrupted labels, each training label is replaced independently with probability equal to the corruption level by a label drawn uniformly from the ten classes. Such a label is the correct one a tenth of the time, so a corruption level in the source's sense is [[uniform label noise]] at nine tenths of that level. Training error is measured on the corrupted training set and test error on the uncorrupted test set. Because training error reaches zero in every run, the reported test error equals the generalization error.

## Remarks

The result is a measurement on three architectures and one dataset. It does not show that every interpolating classifier is benign, and it does not separate the effect of fitting the corrupted labels from the effect of learning features from the uncorrupted images. The paper calls the observation a challenge to explanations of generalization, not benign overfitting; the name and the analysis in linear regression come from [[bartlett2020benign]].
