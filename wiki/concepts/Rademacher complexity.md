---
type: concept
summary: "A data-dependent measure of how well a class can fit random signs; the classical route from capacity to generalization bounds."
home: "[[Generalization]]"
prerequisites: ["[[Uniform convergence]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The Rademacher complexity of a class measures how well the class can fit random signs, and a class whose Rademacher complexity is small cannot overfit: its empirical risks are close to its true risks, and its empirical risk minimizer generalizes.

Lead paragraph: **Rademacher complexity** is the classical, data-dependent measure of the capacity of a hypothesis class: the expected maximum correlation of the class with random $\pm 1$ labels on a sample, taken over the draw of the labels and of the sample itself ([[Rademacher complexity (definition)]]). It is the bridge between the empirical risk of a class and its true risk: a bound on the Rademacher complexity of a loss class bounds the uniform convergence gap of the class, and with it the generalization gap of the empirical risk minimizer ([[A Rademacher bound controls the uniform convergence gap of a bounded loss class]]). It is also what [[zhang2017understanding]] turns against it as an explanation of generalization in deep networks: the classes of the networks that fit random labels have, they expect, a Rademacher complexity near its trivial upper bound, so the bounds built on it are vacuous for them; [[dziugaite2017computing]] compute such bounds on SGD solutions of ReLU networks and find them vacuous.

## Intuition

> [!intuition] Why random signs measure capacity
> The Rademacher complexity of a class is the expected maximum correlation of the class with random $\pm 1$ labellings of a finite sample, averaged over the random labelling and over the draw of the sample: it measures how well the class can fit random signs, a quantity [[zhang2017understanding]] write that it "measures ability of H to fit random ± 1 binary label assignments".

A class that can correlate with every random labelling of the sample has a large Rademacher complexity, and one that cannot has a small one. The measure is data-dependent because the average is taken over the sample the class is trained on: the same class can have a small Rademacher complexity on one dataset and a large one on another.

## The smallest model that shows it

The bound of [[A Rademacher bound controls the uniform convergence gap of a bounded loss class]] turns the Rademacher complexity of the loss class into a bound on the generalization gap of the empirical risk minimizer: twice the complexity of the loss class, plus a confidence term that vanishes as the sample grows. For networks, the model that shows what the measure cannot do is the one of [[zhang2017understanding]]: [[zhang2017understanding]] expect that the empirical Rademacher complexity of a class that fits random labels perfectly is near its trivial upper bound, which does not lead to useful generalization bounds in realistic settings, and the same candidate architecture trained on the true data and on a copy with the true labels replaced by random labels has the same optimizer and the same hyperparameter settings.

## Formal statement

![[Rademacher complexity (definition)]]

![[A Rademacher bound controls the uniform convergence gap of a bounded loss class]]

![[A spectral-norm bound controls the margin error of a network]]

![[A Rademacher lower bound for ReLU networks scales with the product of spectral norms]]

## Evidence and limits

The measure is proved to control generalization: [[A Rademacher bound controls the uniform convergence gap of a bounded loss class]] bounds the generalization gap of the empirical risk minimizer by twice the Rademacher complexity of the loss class, and [[bartlett2017spectrally]] derive a spectral-norm bound through the Rademacher complexity of the margin-loss class. Its limits are the ones the random-label experiments show. [[zhang2017understanding]] expect that the empirical Rademacher complexity of the classes of the networks they test, which fit random labels perfectly, is near its trivial upper bound, so the bound is vacuous for them, and that the generalizations of the norm-based bounds to other norms "do not seem to explain the generalization behavior that we observe". [[dziugaite2017computing]] compute the path-norm Rademacher bounds of [[neyshabur2015norm]] for ReLU networks on SGD solutions and find them vacuous, even with an optimistic choice of the constant.

## Relation to other ideas

- [[Uniform convergence]] is the property the Rademacher complexity bounds: the complexity bounds the uniform convergence gap of the class, and the generalization gap of the empirical risk minimizer follows.
- [[VC dimension]] and the fat-shattering dimension are data-independent measures of the same capacity; [[zhang2017understanding]] write that the reasoning of their random-label experiments "applies to VC-dimension and its continuous analog fat-shattering dimension, unless we further restrict the network".
- [[Algorithmic stability]] is a property of the training algorithm rather than of the class: uniform stability does not take the data or the distribution of the labels into account ([[zhang2017understanding]]), while the Rademacher complexity is a property of the class on the sample.
- [[Data augmentation theory]] uses the Rademacher complexity of the augmented loss class: [[chen2020group]] show that averaging the loss over a group action decreases it, and that under approximate invariance the bound gains a Wasserstein bias term while the complexity can fall ([[Approximate invariance trades a Wasserstein bias for variance reduction]]).
- [[Generalization puzzle]] is the question the random-label experiments of [[zhang2017understanding]] put back: they "rule out all of VC-dimension, Rademacher complexity, and uniform stability as possible explanations for the generalization performance of state-of-the-art neural networks".