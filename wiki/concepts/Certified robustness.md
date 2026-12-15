---
type: concept
summary: "Classifiers with a proved radius inside which the prediction cannot change, by randomized smoothing or by bounds propagated through the network."
home: "[[Generalization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Certified robustness is a guarantee about a classifier at one input, proved by methods such as smoothing it with noise or bounding its activations over a perturbation ball, and it is different in kind from robustness that no attack has yet broken.

**Certified robustness** is the property of a classifier whose prediction is proved constant on a chosen set of perturbations around an input, such as an $\ell_2$ or $\ell_\infty$ ball. It matters because the empirical failure of many proposed defenses showed that failing to find an adversarial example is not evidence of robustness: a certificate replaces the search for an attack with a proof that none inside the set changes the prediction ([[cohen2019certified]]). The page states the property and the [[Certified radius|certified radius]] it comes with, and presents two ways of obtaining it: [[Gaussian smoothing of a classifier|Gaussian smoothing]], which turns an arbitrary base classifier into a classifier with a tight $\ell_2$ certificate, and [[Interval bound propagation]], which propagates bounds through a feed-forward network to certify an $\ell_\infty$ ball and can also be used for training.

## Intuition

The two methods certify robustness by different means and under different conditions ([[cohen2019certified]]; [[gowal2019effectiveness]]).

Randomized smoothing leaves the base classifier alone and asks only how often it predicts each class under Gaussian noise around the input. If one class is returned with a large enough probability, then even after the input is moved, the noise is still more likely to return that class than any other, as long as the move is small compared with the noise. The source proves the largest radius for which this probability argument can work given the class probabilities alone ([[cohen2019certified]]). Because the argument uses no property of the base classifier beyond those probabilities, it applies to any classifier, including large networks.

Interval bound propagation takes a given network and computes an interval around the value of every activation for all inputs in a ball around the input. The intervals are axis-aligned boxes that contain the set of reachable activations, so a bound that separates the true class from every other class proves that the prediction is constant on the ball. The propagated box is a sound over-approximation and not an exact description, so the procedure may fail to certify a network that is in fact robust; [[gowal2019effectiveness]] show that training the network with the same bound lets the network adapt so that the bound becomes tight in practice.

## The smallest model that shows it

For Gaussian smoothing, the smallest case is two classes. [[cohen2019certified]] sketch the proof there by asking which base classifier makes the shifted Gaussian least likely to be classified as the top class at $x$, and show that the worst case is a linear classifier whose decision boundary is normal to the perturbation (Section 3.1). A linear base classifier is already certifiable, and its smoothed version is identical to it: the certificate then reproduces the distance to the decision boundary exactly (Appendix B). This is the setting in which the role of the two class probabilities, and of the noise level, can be seen directly.

For interval bound propagation, the smallest case is a single affine layer. On an affine map the propagated box is computed by two matrix multiplies on the midpoint and the half-width, and a monotone element-wise activation is applied to the two endpoints of the interval ([[gowal2019effectiveness]], Section 3). Composing such layers gives the bounds of the procedure below.

![[Gaussian smoothing of a classifier]]

## Formal statement

The property and the quantity it certifies are stated first, following [[cohen2019certified]].

![[Certified robustness (definition)]]

![[Certified radius]]

The smoothing method of [[cohen2019certified]] produces a classifier whose prediction is certified on an $\ell_2$ ball whose radius depends on the noise level and on the class probabilities under the noise.

![[Randomized smoothing certifies an l2 radius]]

The source [[cohen2019certified]] shows that the radius cannot be increased if only those probabilities are known.

![[The randomized smoothing radius is tight]]

The interval method of [[gowal2019effectiveness]] applies to networks whose layers are affine or monotone element-wise activations.

![[Feedforward network with affine layers and monotone element-wise activations]]

![[Interval bound propagation]]

The bounds of [[gowal2019effectiveness]] give a proof of robustness on an $\ell_\infty$ ball when the propagated interval separates the true class from every other class.

![[Interval bound propagation certifies an l-infinity ball]]

## Evidence and limits

Randomized smoothing is evaluated by sampling the base classifier on Gaussian-corrupted copies of the input, because the exact probabilities are not computable for a neural network. The source gives Monte Carlo procedures whose guarantee holds with a stated failure probability, and reports approximate certified accuracies on CIFAR-10 and ImageNet ([[cohen2019certified]]). On ImageNet a ResNet-50 base classifier reaches a certified top-1 accuracy of 49% at an $\ell_2$ radius of 0.5 for noise level 0.25.

![[Randomized smoothing attains certified accuracy on ImageNet]]

Interval bound propagation is paired with a training loss that mixes the clean cross-entropy with the cross-entropy of the worst-case logits from the propagated bounds, and a curriculum that raises the perturbation radius during training ([[gowal2019effectiveness]]). Trained this way, networks reach verified error rates reported by the source on MNIST, CIFAR-10 and SVHN.

![[Interval bound propagation training achieves verified robustness on image datasets]]

The limits of the two methods are different ([[cohen2019certified]]; [[gowal2019effectiveness]]). The guarantee of [[cohen2019certified]] is for an $\ell_2$ ball around a single input and for isotropic Gaussian noise, and the source says only that it suspects other noise distributions may induce robustness to other perturbation sets such as general $\ell_p$ norm balls. Certification requires estimating the class probabilities to a confidence bound, and the source reports approximate certified accuracies rather than exact test-set ones. The interval bound of [[gowal2019effectiveness]] is sound but incomplete, and it is stated for feed-forward networks with affine and monotone element-wise layers and for $\ell_\infty$ balls; the source's experiments are on image classification, and its ImageNet experiment uses downscaled images. In both papers the guarantee holds at the points where a certificate is obtained and with the failure probability stated for the Monte Carlo procedure in the smoothing case; the smoothing certificate guarantees only that the prediction does not change inside the ball, while the interval bound certificate, when the bound separates the true class from every other class, certifies that the network predicts the true label throughout the ball.

## Relation to other ideas

The property is about the same perturbations as [[Adversarial perturbation]] and [[Robust classification error]], but it controls the worst case by a proof rather than by an attack ([[cohen2019certified]]; [[gowal2019effectiveness]]). The empirical alternative is [[Adversarial training]], which searches for perturbations during training with an attack such as [[Projected gradient descent adversary|projected gradient descent]]; a certified method may either bound the predictions of a trained network or train the network to make the bound tight, as interval bound propagation training does.

A different route to a certificate bounds the [[Lipschitz constant]] of the network, which limits how much the output can change for a given change of the input; such Lipschitz bounds tend to be very loose on expressive networks ([[cohen2019certified]], Section 2), while interval bound propagation propagates bounds through a layered feed-forward network ([[gowal2019effectiveness]], Section 3). Smoothing, by contrast, places no restriction on the base classifier at all.

The statistical question of how many samples robust classification needs in general is the subject of [[Robust generalization]]; the papers here ([[cohen2019certified]]; [[gowal2019effectiveness]]) ask what a particular classifier and a particular certificate can guarantee at an input, not what any classifier can learn from a sample.
