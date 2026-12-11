---
type: result
summary: On CIFAR-10, label-noise SGD started at two zero-training-error ResNet18 solutions that generalize poorly leaves them, lowers the trace of the Hessian and reaches test accuracy at or near the SGD baseline.
rigor: empirical
provenance: published
source: "[[damian2021label]]"
locator: "Section 4, Figure 3"
assumes: ["[[CIFAR-10]]", "[[Randomized label flipping]]", "[[Cross-entropy loss]]", "[[Label-noise stochastic gradient descent]]", "[[Initialization at a zero-training-error global minimizer]]", "[[No explicit regularization]]"]
shows: ["[[Flatness (definition)]]"]
models: []
architectures: ["[[Convolutional networks]]"]
review: draft
---

Train ResNet18 on CIFAR-10 with the [[cross-entropy loss]] and [[label-noise stochastic gradient descent]], with batches of 256 examples, 20% of the training labels replaced by [[randomized label flipping]], and [[no explicit regularization]] in the label-noise runs: no data augmentation and no weight decay. Start the run once at a full-batch global minimizer with zero training error whose test accuracy is 76%, and once at an adversarial initialization with zero training error whose test accuracy is 48% ([[initialization at a zero-training-error global minimizer]]). The full-batch starting point is obtained by training on the true labels with label smoothing of 0.2, the value the source uses so that the expected objective matches that of the label-noise runs; the adversarial starting point is obtained by first training the network to memorize random labels without label smoothing and then on the true labels with label smoothing of 0.2. In both runs label-noise SGD leaves the starting point, lowers the trace of the Hessian of the training loss, which the paper uses as a lower bound on its regularizer, and reaches test accuracy at the minibatch-SGD baseline from the first start and within one percentage point of it from the second. The test accuracy is strongly correlated with the trace of the Hessian throughout training, and the paper reports the median over three random seeds.

```quote
Experiments were run with ResNet18 on CIFAR10 [17] without data augmentation or weight decay. The experiments were conducted with randomized label flipping with probability $0.2$ (see Appendix E for the extension of Theorem 1 to classification with label flipping), cross entropy loss, and batch size 256. Because of the difficulty in computing the regularizer $R(\theta)$, we approximate it by its lower bound $\tr\nabla^{2}L(\theta)$. Figure 3 shows the test accuracy and $\tr\nabla^{2}L$ throughout training.

SGD with label noise escapes both zero training loss initializations and converges to flatter minimizers that generalize much better, reaching the SGD baseline from the fullbatch initialization and getting within $1\%$ of the baseline from the adversarial initialization. The test accuracy in both cases is strongly correlated with $\tr\nabla^{2}L$.
```

## Method

The network is ResNet18 with GroupNorm in place of batch normalization, with a fixed group size of 32, so that the per-sample gradients are independent within a batch. The paper runs two experiments, one for each starting point. The full-batch initialization is the endpoint of full-batch gradient descent from a random start, with label smoothing of 0.2; its test accuracy is 76%. The adversarial initialization is produced by first training the network to memorize random labels, without label smoothing, and then on the true labels with label smoothing of 0.2, which reaches zero training loss with 48% test accuracy. The source calls both global minimizers of the training loss, so minibatch SGD would stay at them. Label-noise SGD is run from each for 1000 epochs with a fixed batch size of 256, a learning rate that rises linearly from zero over 300 epochs and then stays constant, and the maximum learning rate varied across runs. The paper measures the training and test accuracy and the trace of the Hessian of the training loss over time, and reports the median over three random seeds with the minimum and maximum as error bars.

## Remarks

- The trace of the Hessian is not the regularizer of the theorem; it is the small-learning-rate limit of it up to a factor of four, which the paper uses because the matrix logarithm is expensive to compute.
- The finding is an observation on one architecture and one dataset. It does not show that every zero-training-error solution is left, nor that the endpoint is a global minimum of the regularized loss.
- The paper does not report a scaling regime for this experiment: the sample size, width and depth are those of CIFAR-10 and ResNet18, and the batch size is 256. The statement therefore records no condition on the regime.
- The test accuracy of the starting points and the end points is measured on the clean test labels of CIFAR-10, not on flipped labels.