---
type: open-problem
summary: "When a shortcut is easier to learn but less accurate than a stable feature, what determines which one dominates after interpolation?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When a shortcut is easier to learn but less accurate than a stable feature, what determines which of the two dominates the trained model after the training data is fit — the features of the data, the model, or the training rule?

## The question

The question is the one the Open problems hub poses: when a shortcut is easier to learn but less accurate than a stable feature, what determines which one dominates after interpolation? No published conjecture states it that precisely, and this page states no conjecture of its own. This page reads the gap as a model of training in which "easier to learn" and "dominates after interpolation" are both defined: that is what is missing for a precise statement. The two halves of the question are already studied apart. [[hermann2024foundations]] separates the predictivity of a feature, how well it agrees with the label, from its availability, how easily the model can use it, and shows that the more available feature can win even when it is less predictive; its theory covers the kernel regime of two-layer fully connected networks, a statement about the kernel of the trained network rather than about training past any threshold. [[labonte2026sgd]] gives a training-dynamics account of the same competition in the XOR model: the spurious feature is learned first and the signal feature is suppressed, but only in the extreme-correlation regime in which the minority group has vanishing probability, and its constant-strength case is simulated, not proved. A precise statement of the question would need, in this page's reading, a model system, a training rule and an interpolation threshold, and would say which of the two features the trained model relies on once the training loss is near zero.

## What is known

**Availability can override predictivity.** On synthetic data with two latent Gaussian features, one more predictive and one more available, trained models rely on the more available feature over what an optimal classifier does, and the effect grows with depth and with the nonlinearity of the activation:

![[Trained models prefer the more available feature over the more predictive one]]

The setting is the two-feature Gaussian mixture of [[Two latent Gaussian features with one amplified as a shortcut]], with the shortcut the less-predictive and more-available feature. The source's theory explains the effect in the kernel regime of two-layer fully connected networks:

![[A linear network's sensitivity gap to feature availability is zero at every order]]

![[A ReLU network's first non-zero sensitivity gap to feature availability is at order nine]]

The first says that a linear network is unbiased to feature availability whatever the amplifications; the second says that a ReLU network's sensitivity gap is zero up to order eight and first non-zero at order nine, with a sign that is positive — bias toward the more available feature — exactly when the more available feature is also the more predictive one, and in particular always when the two features are equally predictive. Both hold under the small-covariance asymptotic of [[A small input covariance in the two-feature Gaussian mixture]].

**The spurious feature is learned first in the XOR model.** On the Boolean hypercube with an XOR target and a spurious correlation of strength [[A spurious correlation of strength lambda in an XOR task on the Boolean hypercube]], online minibatch SGD on a two-layer ReLU network drives the majority group to full accuracy and the minority group to none, in the extreme-correlation regime in which the spurious strength vanishes with the dimension:

![[SGD drives the majority group of the XOR task to full accuracy and the minority group to none]]

Outside that regime the picture changes, and the source's simulations find that the signal can be learned, the spurious feature is not forgotten, and the network decomposes into disjoint subnetworks:

![[The XOR signal can be learned when the spurious correlation is constant, and the spurious feature is not forgotten]]

**Invariant learning can fail.** The competition is also studied through invariant risk minimization: with enough diverse environments the invariant predictor is recoverable, but on two-bit environments abstracting Colored MNIST the scalar variant of the objective can select a non-invariant predictor whose loss on a reversed-correlation test environment exceeds empirical risk minimization's:

![[Invariant risk minimization recovers the invariant predictor from enough diverse environments]]

![[Invariant risk minimization can fail to capture invariance on two-bit environments]]

The two papers prove, in their own terms, what the training environments must contain for the invariant predictor to be recoverable: arjovsky2019invariant's Theorem 9 says that in a linear setting with independent noise, a rank-$r$ representation elicits the invariant predictor of all environments when the training environments lie in linear general position of degree $r$, and kamath2021invariant's Section 3 exhibits, on two-bit environments abstracting Colored MNIST, that the scalar variant can select a non-invariant predictor whose loss on a reversed-correlation test environment exceeds empirical risk minimization's, and that no number of further training environments of the same family repairs it. Neither paper frames its result as training dynamics or as a position in training relative to an interpolation threshold; that connection is this page's reading of them against the question above.

## What a solution would have to show

A solution would settle the question in one of the two settings above, or in a new one that has both: a model of training in which the shortcut and the stable feature are both learnable and the training loss can be driven near zero. This page reads the requirement as follows: for a stated model system, training rule and regime, show which feature the trained model relies on once the training data is fit, and what the determining quantity is. Two of the gaps are the papers' own. [[hermann2024foundations]]'s theory is a statement about the kernel of the trained network, not about training past the point where the training loss reaches zero, and its experiments measure probe-based reliance of trained models on synthetic data and on vision benchmarks. [[labonte2026sgd]]'s theorem needs the spurious strength to vanish with the dimension, and its constant-strength findings are simulations of one model with an idealized single-neuron analysis beside them, with the full analysis left open. What the results suggest — the page's reading, not a claim the sources make together — is that the answer depends on all three parts of the setup: the data, the model and the training rule. A solution would have to say how.

## Approaches tried

**Separating predictivity from availability, and measuring reliance.** [[hermann2024foundations]] constructs synthetic data in which the two factors are manipulated independently, measures the reliance of trained models relative to an optimal classifier, and proves in the kernel regime that linear networks are unbiased to availability while ReLU networks are biased toward it at order nine. It stops at the kernel regime: its theory follows the sensitivity of the trained network's kernel rather than its training dynamics past the point where the training loss reaches zero, and it needs the small-covariance asymptotic and a quadratic approximation of the ReLU kernel.

**A training-dynamics account in the XOR model.** [[labonte2026sgd]] characterizes the feature-learning dynamics of online minibatch SGD on a two-layer ReLU network in three phases, and proves that the spurious feature dominates when its correlation is extreme. It stops at the extreme-correlation regime: its constant-strength case is simulated, its idealized single-neuron analysis gives a crossing time but no full theory, and the source states that a full analysis "will likely require new techniques".

**Invariant learning across environments.** [[arjovsky2019invariant]] and [[kamath2021invariant]] study what the training environments must contain for the invariant predictor to be identified, and what an invariant objective selects. They stop at the choice of a predictor: the failure result shows that even the right objective can select a predictor that does worse out of distribution, but neither paper follows which feature a trained model comes to rely on over training, or what happens after the training data is fit.