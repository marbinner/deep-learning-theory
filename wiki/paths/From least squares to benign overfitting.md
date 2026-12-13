---
type: path
summary: Why a model that interpolates noisy data can still generalize, from the classical bias-variance picture to the high-dimensional linear and kernel models in which the answer is computed.
prerequisites: []
review: draft
---

For a reader who knows the classical account of generalization, in which a model that fits its training data too well pays in variance, and who wants to see why networks that fit noisy data exactly can still predict well. At the end they will know the measurements that broke the classical account, and the linear and kernel models in which the risk of an interpolating predictor is computed exactly. They will also know when interpolating noise is harmless, when it does bounded harm, and when it does unbounded harm.

## Steps

1. [[Supervised learning setup]]: the population risk and the empirical risk, and the gap between them, which is what generalization is about.
2. [[Bias-variance decomposition]]: the classical account, in which the test error splits into a squared bias, a variance over training samples and the noise, and a model flexible enough to fit everything is expected to pay in variance.
3. [[Generalization puzzle]]: networks fit random labels perfectly and still generalize on real ones, so the capacity of the model class alone cannot explain why they generalize.
4. [[Memorization of random labels]]: the measurement behind the puzzle, on CIFAR-10 and ImageNet.
5. [[Pseudoinverse and least squares]]: the minimum-norm solution of a linear system, the interpolator that the next pages analyse.
6. [[Linear regression]]: least squares in high dimension, with and without a ridge penalty, where the risk of interpolation can be analysed exactly.
7. [[Double descent]]: the test error peaks where a model just manages to fit its training data and falls again as the model grows, where the classical picture predicts a U.
8. [[Benign overfitting]]: when the data has many unimportant directions, interpolating noisy labels costs almost nothing in test error.
9. [[Effective ridge regularization]]: the mechanism, in which the unused directions of an overparameterized model act as a ridge penalty on the rest.
10. [[Kernel ridge regression]]: the same questions in a feature space of infinite dimension, the setting of the kernel limit of wide networks.
11. [[Tempered and catastrophic overfitting]]: the whole range of what interpolating noise can do to the test error, from nothing through bounded harm to unbounded harm, and what decides which.
