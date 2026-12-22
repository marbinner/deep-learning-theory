---
type: concept
summary: "Gradient noise attracts training to invariant sets of parameter space that correspond to simpler subnetworks."
home: "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[SGD noise]]"]
frameworks: ["[[Stochastic differential equation approximations of SGD]]"]
models: ["[[Deep linear network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> If every minibatch step preserves a set of weights, the gradient noise across the set vanishes on it, and this noise can draw training onto the set even where the loss pushes away from it. If only the average gradient preserves the set, the noise does not in general vanish there, and it pushes training off the set.

**Stochastic collapse** is the attraction of [[Stochastic gradient descent (definition)|stochastic gradient descent]] to a set of weights by its own noise ([[chen2023stochastic]]). The set is one that no minibatch step can leave: for example all weights for which one neuron is dead, or for which two neurons are equal. The weights in such a set compute a function that a smaller network computes too. So the noise can make a large network simpler, and it can do so against the gradient of the loss. This page says which sets have the property, when the noise attracts and when it does not, and what is proved about each. It also treats the sets that look alike and behave in the opposite way: sets that come from a symmetry of the data, which only the average over the data preserves.

```figure
id: noise-near-two-invariant-sets
title: Noise across a set that every batch preserves, and across one that only the average preserves
about: In each half the horizontal line is a set of weights and the dots are three positions of the weights at growing distance from it. The bar through a dot is the range of the random part of one step across the set. On the left, where every batch preserves the set, the bar shrinks in proportion to the distance and is gone on the set. On the right, where only the average gradient preserves it, the bar has about the same length everywhere, also on the set. The lengths are chosen for the picture and are not measured.
frame: 0 .. 14 | -2.4 .. 5.8
text: (3.4, 5.2) | kept by every batch
text: (10.6, 5.2) | kept by the average only
line: (0.4, 0) (6.4, 0) | | grey
line: (7.6, 0) (13.6, 0) | | grey
line: (3.4, 0.7) (3.4, 1.7) |
line: (5.4, 1.75) (5.4, 4.25) |
line: (8.6, -1) (8.6, 1) | | second
line: (10.6, 0.2) (10.6, 2.2) | | second
line: (12.6, 2) (12.6, 4) | | second
dot: (1.4, 0) |
dot: (3.4, 1.2) |
dot: (5.4, 3) |
dot: (8.6, 0) | | second
dot: (10.6, 1.2) | | second
dot: (12.6, 3) | | second
text: (3.4, -1.8) | the noise can pull in
text: (10.6, -1.8) | the noise pushes out | second
```

## Intuition

**Why noise can attract.** Suppose that the random part of a step is proportional to the distance from the set. Each step then multiplies the distance by a random factor. If the distance falls by 40% in one step and rises by 50% in the next, the factor over the two steps is $0.6\times1.5=0.9$. The average of the two changes is a rise by 5%, and still the distance shrinks. What counts for a product of many factors is the average of their logarithms, and random variation lowers it. [[Stochastic calculus basics]] derives the same effect in continuous time.

**Why this needs every batch to preserve the set.** Noise that is proportional to the distance is zero on the set. This is the case when the gradient of every single example, taken at a point of the set, points along the set. Then no batch can push the weights out.

**Why a symmetry of the data is different.** Let a set be preserved because the training data look the same after a transformation, such as a rotation. The gradient of one example does not know about the other examples, and it can point out of the set. Only the sum over all transformed examples cancels. A batch contains a few of them, so its gradient has a random part across the set, also on the set itself. No product of factors arises. The noise adds a random amount at every step, and it takes the curvature of the loss to hold the weights near the set.

| | every batch preserves the set | only the average gradient preserves it |
|---|---|---|
| Comes from | a symmetry of the loss of every example | a symmetry of the data as a whole |
| Example | a dead neuron, two equal neurons | equivariant layers with sampled augmentation |
| Noise across the set, on the set | zero | not zero |
| Noise across the set, near it | grows with the distance | about constant |
| Noise can draw training onto the set | yes, under a condition | no |
| Curvature of the loss can draw training onto the set | yes | only up to a distance set by the noise |

For saddles of the loss, [[ziyin2023type]] makes the same distinction. It separates the saddles at which the noise vanishes from those at which it does not, and finds that the first kind is much harder to leave.

## The smallest model that shows it

Both cases can be seen with one weight and two gradients, for stochastic gradient descent itself.

**A set that every step preserves.** Take the model $f(x;\theta)=\theta^2x$, a linear unit with equal incoming and outgoing weight. The training sample has two examples with input $x=1$ and labels $-2$ and $2.5$. With the loss $\frac12(f-y)^2$, a step on an example with label $y$ is

$$\theta\ \to\ \theta\,\bigl(1+2\eta y-2\eta\theta^2\bigr).$$

The unit is dead at $\theta=0$, and every step keeps it so. The training loss prefers a live unit: it is smallest at $\theta^2=0.25$, the mean label. Now take $\eta=0.1$, and let $\theta$ first be small. A step on both examples multiplies $\theta$ by $1.05$, so gradient descent leaves zero. Steps on single examples multiply it by $0.6$ or by $1.5$, each half of the time. The product of the two is $0.9$. After many steps the unit is dead, although zero is a maximum of the training loss. The start need not be small: up to $\lvert\theta\rvert=1.7$ the term $-2\eta\theta^2$ makes the factors smaller and not negative.

The learning rate decides. The product is $(1-4\eta)(1+5\eta)=1+\eta-20\eta^2$, which is below one if $\eta>0.05$. The diffusion model below puts the threshold at $0.049$, so it is a good approximation here. For a smaller learning rate the unit stays alive. There is a limit above as well: for $\eta>0.34$ the product is below $-1$, the steps overshoot, and zero repels again. The diffusion model does not show this.

**A set that only the average preserves.** Take $f(x;\theta)=\theta x$, one example with $x=1$ and $y=1$, and augmentation that replaces $x$ by $-x$ and keeps the label. A model that treats $x$ and $-x$ alike has $\theta=0$. With both signs in the batch, a step is $\theta\to(1-\eta)\theta$. It keeps zero, and it even goes to zero from any start. With one random sign, it is

$$\theta\ \to\ (1-\eta)\,\theta\ \pm\ \eta .$$

From $\theta=0$ the first step already leaves zero. In the long run $\theta$ has mean zero and standard deviation $\sqrt{\eta/(2-\eta)}$, which is $0.23$ for $\eta=0.1$ and $0.07$ for $\eta=0.01$. The loss pulls towards the set all the time, and the weights never settle on it.

## Formal statement

### Sets that every step preserves

![[Invariant set of stochastic gradient descent]]

A symmetry of the loss of every example gives such a set:

![[The fixed set of a reflection symmetry of every example's loss is preserved by every minibatch step]]

In a neural network the two standard cases are a dead neuron and a pair of equal neurons:

![[Dead and duplicated neurons stay so under every minibatch step]]

These three statements are about the algorithm with any learning rate. They say what happens to weights that are in the set. The next ones ask what happens to weights that are close to it.

### When the noise attracts

![[Stochastically attractive invariant set]]

The first result is about the algorithm itself, for losses that are quadratic along one direction. It is the general form of the product of factors in the smallest model:

![[Stochastic gradient descent with one noisy curvature converges to a critical point exactly if the mean logarithm of its step factor is negative]]

For other losses with one parameter there is a sharp condition too. It weighs the curvature of the loss against the curvature of the noise at the invariant point. It is proved for a diffusion model of stochastic gradient descent and not for the algorithm:

![[Gradient noise makes an invariant point attractive when half its curvature outweighs the negative curvature of the loss]]

For an affine set of any dimension there is a condition that is sufficient, again for the diffusion model:

![[An affine invariant set attracts the diffusion model of SGD if a curvature condition holds in every normal direction]]

The last two conditions differ in more than the number of dimensions. In the diffusion model, noise always helps if there is one direction across the set. With several, noise that is spread over all of them carries the weights away sideways, and it helps only if enough of it points along the line to the set.

### Sets that only the average gradient preserves

The standard example is a network whose layers commute with a group of transformations of the input, such as quarter turns of an image. Training on the average over all transforms keeps the layers in this form:

![[Gradient flow on the group-averaged loss keeps equivariant layers equivariant]]

The theorem is for exact gradients of the averaged loss, at all times. The conditions for attraction above do not apply to a run with sampled transforms, since the noise across the set is not zero on it. Whether training stays near the set is then a matter of curvature. Augmented training can be unstable where training with built-in equivariance is stable:

![[Augmented and equivariant training share their equivariant stationary points but not the stable ones]]

Something exact does survive sampling. A single run is not held in the set. But if the start prefers no direction, the noise does not either, and the mean over runs keeps the symmetry:

![[The mean of networks trained by SGD with random augmentation is equivariant at every step]]

The same distinction applies to two sets of transformer weights that come from the interchangeability of tokens or of the vertices of a graph. Both are preserved by exact gradients: [[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning]] and [[The relabelling-symmetric weights of the search layer are invariant under gradient flow]]. Neither is a set that every minibatch preserves.

## Evidence and limits

**A case that can be solved.** In a two-layer linear network with label noise, the noise removes the weak modes of the data and leaves the strong ones:

![[Label noise keeps the weak modes of a two-layer linear network from being learned]]

**Image classifiers.** Some layers of trained networks contain many neurons that are nearly dead or nearly equal, and typically more of them after training at a larger learning rate:

![[Larger learning rates leave fewer independent neurons in trained image classifiers]]

These runs also used weight decay, which shrinks unused neurons without any noise. The dependence on the batch size was not the one that the diffusion model predicts. So the measurement agrees with stochastic collapse for the learning rate, and it does not separate it from other causes.

**Augmentation with small batches.** Here the noise acts in the other direction, as in the second model above:

![[Small batches of augmented data push the layers of a network off the equivariant set]]

Large batches keep the weights near the set, but the set does not attract them. In a second experiment of the same paper, with fully connected networks, four groups and gradients summed over the whole training set, the distance from the set grows slowly in every case ([[nordenfors2025optimization]], Appendix E.2).

A related measurement for a transformer is [[Training on sampled relabellings leaves the symmetric weights of the search layer and comes back]]: small batches carry the weights far from the set early in training, much larger ones do not, and later the weights return. Why they return is not explained there.

**What is not proved.**

- *Attraction for the algorithm.* Invariance is proved for stochastic gradient descent. In the sources of this page, attraction is proved for it only when the step across the set is linear, as for a quadratic loss. For other losses it is proved for a stochastic differential equation at a fixed learning rate. [[Lifetime of a diffusion approximation to SGD]] asks how long such an equation can be trusted.
- *Attraction from far away.* In the theorems about the diffusion model, attractive means that weights that start close to the set stay close to it, for all time and with high probability. These theorems give no time to reach the set and no size of the region that it draws in.
- *Attraction to the sets of whole neurons.* The condition for sets of any dimension cannot hold for a dead neuron or for two equal neurons, for the reason given in the remarks of that theorem. [[chen2023stochastic]] gives a proof only for a single neuron with one input and one output and for the linear network above. [[ziyin2023type]] has the exact condition for a single linear neuron in discrete steps, close to zero weights (Proposition 1). For larger networks there are only training runs.
- *A benefit for generalization.* [[chen2023stochastic]] argues that fewer independent neurons help. It shows this for the linear network, by formulas for the training and the test error in a limit of many dimensions (Appendix I.3) and by simulations, and as a correlation in image classifiers. It has no statement about the test error of other networks.

## Relation to other ideas

- [[SGD noise]] describes the size and the shape of the noise. Here what matters is where it vanishes.
- [[Implicit regularization of SGD]] is about noise that favours flat minima. Stochastic collapse does not need a minimum: the invariant set can lie at a maximum of the loss, as in the smallest model.
- [[Label noise and implicit regularization]] studies label noise near weights that fit the data. The dying modes on this page are weak directions of the data that are never fitted.
- [[Symmetries of the loss landscape]] treats symmetries as a source of many equal minima. Here it is the points that a symmetry leaves fixed that matter.
- [[Learned equivariance]] and [[Data augmentation theory]] ask what a network learns from transformed data. This page adds why a single run with sampled transforms does not end exactly in the equivariant weights.
- [[Learning dynamics of deep linear networks]] has the noise-free version of the solvable case, in which every mode of the data is learned in the end.
- [[Closure of training on a small state]] asks when training can be followed through a few numbers. An invariant set gives such a description for weights inside it, and attraction would extend it to weights nearby.
- [[Neural collapse]] shares only the name. It is about the last-layer features of the classes at the end of training.
