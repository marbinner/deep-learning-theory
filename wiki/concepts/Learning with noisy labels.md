---
type: concept
aliases: [Learning from noisy labels]
summary: "What networks learn when part of the labels are wrong, and when they memorize the wrong ones."
home: "[[Generalization]]"
prerequisites: ["[[Generalization puzzle]]", "[[Memorization of random labels]]"]
frameworks: ["[[Statistical learning theory]]"]
models: ["[[Gaussian mixture classification]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> When part of the training labels are wrong, a network first learns the examples whose labels are right, and if training continues it fits the wrong ones too; on image classification the test error this costs grows with the number of wrong labels, and a loss whose values over the classes sum to a constant does not change which classifier is best under uniform noise.

**Learning with noisy labels** is classification in which some of the training labels are not the labels of their inputs. The labels may be wrong because they were collected from web pages or from crowds of annotators, as [[liu2020early]] describe, and the test labels are usually assumed to be right. The subject sits at the applied end of the [[Generalization puzzle]]: in the experiments of [[zhang2017understanding]] the network that fits the wrong labels is the same network, with the same size and optimizer, as the one that fits the right ones, so the question is what it learns while it does so and how much of the error survives.

## Intuition

Two phases are reported. Early in training the gradient of the cross-entropy is an average over the training examples, and while the classifier is still far from the target the terms of the examples with correct labels point in a common direction, so the average points there too: the classifier learns the pattern that the correct majority share, and its predictions on many wrongly labelled examples move towards their true classes. Later, once the correct examples are fitted, their terms of the gradient become small, and the terms of the wrong examples, which still point away from the true labels, dominate; the classifier then fits the wrong labels as well. This is the account that [[liu2020early]] give for their linear model, and [[arpit2017closer]] report the two phases in networks.

The loss can decide whether fitting the wrong labels changes which classifier is best. If the values of the loss over the classes sum to the same constant for every input and every classifier, then under uniform noise below a level of one minus one over the number of classes, the risk with the noisy labels is an increasing affine function of the risk with the clean labels, and the two have the same minimizer. The cross-entropy does not have this property, and the mean absolute error does ([[ghosh2017robust]]).

## The smallest model that shows it

A linear classifier on two Gaussian clouds with a fraction of the labels flipped is small enough to prove both phases, and [[liu2020early]] analyse it. It has the two ingredients that the intuition needs: a direction in which the correct examples agree, and enough dimensions orthogonal to it for the wrong labels to be fitted.

![[Early learning and memorization in a two-cluster linear model]]

In the model of [[liu2020early]], the inputs are drawn from two Gaussian clouds around the opposite centres $\pm v^\star/\sqrt{d}$, the cluster variance is small, and each label is replaced, with probability $\Delta_{\text{rep}}$, by a label drawn uniformly from the two classes, so that it is flipped with probability $\Delta_{\text{rep}}/2$, with $\Delta_{\text{rep}}$ at most one half. A linear classifier is trained by gradient descent on the cross-entropy. When $d/n$ lies just below one, the theorem says that for a long initial stretch the negative gradient stays correlated with the direction of the clusters and the accuracy on the wrongly labelled examples rises; during the same stretch the gradient coefficients of the clean examples shrink and those of the wrong examples grow; and in the limit the classifier fits every noisy label. The proof separates the two effects: while the weight vector is not yet aligned with the clusters the coefficients of all examples are similar and the correct majority sets the direction, and once it is aligned the gradient acquires components orthogonal to the clusters, of which there are enough in high dimension to fit the noise (Appendix A of [[liu2020early]]).

The theorem of [[liu2020early]] is about a linear classifier, not a deep network, and its regime is asymptotic. What it establishes is that early learning and later memorization do not need depth or a particular architecture: a high-dimensional linear problem with label noise has both.

## Formal statement

The empirical regularity is measured first on image classifiers. [[zhang2017understanding]] replace a fraction of the labels of CIFAR-10 by labels drawn uniformly from the ten classes and train the same networks as on the clean data. The networks fit every corrupted training set, and their test error rises with the fraction of corrupted labels towards the chance level.

![[Deep networks fit corrupted labels and lose accuracy gradually]]

The order of the two phases is visible in the validation accuracy. [[arpit2017closer]] mix real and random labels, and report that a network reaches its best accuracy on the clean validation set before its training accuracy becomes high, after which the validation accuracy falls as the network fits the random labels; the complexity of its decision boundary, measured by the critical sample ratio, grows over the same range.

![[Networks learn simple patterns before fitting random labels]]

On the side of the loss, the statement that survives the noise is a statement about the minimizer of the risk rather than about the parameters that training reaches. [[ghosh2017robust]] prove that a symmetric loss makes risk minimization tolerant to uniform label noise below a noise level of one minus one over the number of classes.

![[A symmetric loss is noise tolerant under uniform label noise]]

The theorem of [[ghosh2017robust]] applies to the mean absolute error, which is symmetric, and not to the cross-entropy, which is not; it says nothing about a finite sample or about gradient descent.

The early-learning phase can also be used rather than only described. [[liu2020early]] add to the cross-entropy a penalty that keeps each prediction close to a running average of its earlier predictions, so that the examples with correct labels keep contributing to the gradient after they have been fitted and the wrong labels are not memorized.

![[Early-learning regularization improves accuracy under symmetric label noise]]

## Evidence and limits

The evidence comes from three kinds of setting, and none of them is the general case.

- **Image classification with simulated noise.** [[zhang2017understanding]] train Inception, AlexNet and multilayer perceptrons on CIFAR-10, and Inception V3 on ImageNet, and [[arpit2017closer]] train two-layer multilayer perceptrons on MNIST and small AlexNet-style networks on CIFAR-10. The corruption is in the training labels, and the test set stays clean.
- **A linear model.** The theorem of [[liu2020early]] is proved for a linear classifier on a two-cluster Gaussian mixture in the limit in which the number of samples and the dimension grow together, with the ratio just below one. The paper writes that bridging the linear and nonlinear models is left for future work.
- **A loss that leaves the minimizer unchanged.** The theorem of [[ghosh2017robust]] is about the minimizer of the risk over a class of classifiers. It does not say that gradient descent on a finite sample reaches that minimizer, and its experiments train small networks on six datasets with symmetric and class-conditional noise.

Two limits are worth stating. First, the harm of wrong labels is not always catastrophic. In the linear model with more parameters than samples, an exact fit of noisy labels can cost little in test error when the covariance has many unimportant directions, which is [[benign overfitting]]; the results on this page are measurements of test error on image classification, where it rises with the noise level, and a theorem about memorization in the two-cluster model. Second, before it memorizes them, a network can predict the true labels of many wrongly labelled examples, and that is the phase whose progress the regularization of [[liu2020early]] uses.

## Relation to other ideas

- **[[Memorization of random labels]].** The extreme case in which every label is replaced is the randomization test of [[zhang2017understanding]]: the network fits the training set and its test error is at chance. This page is about the same question away from that extreme, where most labels are still right.
- **[[Benign overfitting]].** Whether an exact fit of noisy labels costs much depends on the data covariance in linear regression, as [[bartlett2020benign]] characterize it. The two subjects ask about the same fit in different settings: the results here are on image classification and on a two-cluster model, and the benign-overfitting results are on linear regression with a covariance whose spectrum separates.
- **[[Interpolation]].** The second phase ends with the training labels fitted exactly, which is the regime of interpolation. [[arpit2017closer]] measure the growth of the decision boundary's complexity as the network moves from the first phase to the second.
- **[[Early phase of training]].** The early-learning phase is a phenomenon of the first epochs: the network's predictions on the clean examples are formed before the noise is fitted, and [[liu2020early]] use them as targets.
- **[[Label noise and implicit regularization]].** A different reading of noisy training treats the noise as a source of gradient noise that changes which minimum the optimizer reaches.
- **[[Statistical learning theory]].** The noise-tolerance theorem of [[ghosh2017robust]] is a statement about risk minimization over a class of classifiers, which is the framework of that page.
