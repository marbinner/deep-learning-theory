---
type: concept
summary: "The point where a network first fits all of its data, viewed as a constraint-satisfaction transition."
home: "[[Optimization]]"
prerequisites: ["[[Hinge loss]]", "[[Interpolation of the training data]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> As the number of parameters of a fully connected network is reduced towards the number of its training examples, there is a point at which it can no longer fit all of the data, and at that point, with the hinge loss, the fraction of unsatisfied examples, the curvature of the loss and the distribution of the margins all change sharply, as they do at the jamming transition of repulsive particles.

**Jamming transition in neural networks** is the name [[geiger2019jamming]] and [[spigler2020jamming]] give to the boundary in the plane of parameters and examples that separates the regime where a fully connected network fits all of its training data from the regime where it does not. The name comes from an analogy with the jamming of repulsive particles: a network fitting its data is like a packing of particles that touches every constraint, and the boundary is like the density at which a packing becomes rigid. The transition is located by the number of training examples $P$ per parameter $N$: above a critical ratio $P/N$ the loss reaches zero, below it the loss stalls at a positive value. The idea matters because it ties the ability to fit the data to the geometry of the loss landscape: the source argues that in the over-parametrized regime, above the transition, the dynamics cannot get stuck in poor minima, because there are not enough constraints to form them.

## Intuition

A network that fits its data satisfies one constraint per example: the output must lie on the right side of the margin. Each satisfied constraint is like a contact between particles, and each unsatisfied one is like a gap. When there are many more parameters than examples, the network sits in a region the source calls over-parametrized, where, under the assumptions the source states, the loss is zero and the landscape is flat and local minima do not exist. As the number of parameters is reduced towards the number of examples, the constraints begin to compete: at some point the network can no longer satisfy them all, the loss becomes positive, and the fraction of unsatisfied examples jumps from zero to a finite value. This is the neural-network counterpart of the jamming transition of repulsive particles, where the density of particles reaches a critical value and the packing becomes rigid; as the analogy predicts, the spectrum of the Hessian of the loss becomes singular at the transition, with many almost flat directions.

The source lists the correspondence between the jargon of particle systems and that of neural networks. The fraction of unsatisfied examples per parameter, $N_\Delta/N$, plays the role of the density of particles; a packing that touches every constraint is isostatic, with one contact per degree of freedom, and a packing with fewer contacts is hypostatic. The source finds that deep fully connected networks fall into the hypostatic universality class, like packings of ellipses, rather than the isostatic class of spheres.

## The smallest model that shows it

The jamming literature had already described the transition for the perceptron, the simplest neural network performing linear classification. The source extends the analogy from the perceptron to fully connected deep networks with a hidden layer, trained with the hinge loss (the cross-entropy loss is tested on random data and shows the same transition, with less sharp spectral effects), on random data taken uniform on the sphere and on the MNIST digits. The source contrasts deep networks with the non-convex perceptron, which lies in the same universality class as spherical particles: deep networks instead jam in a manner similar to ellipses.

## Formal statement

The transition is the point $N^\star$ at which training stops fitting all of the data:

![[Number of parameters needed to fit the data]]

For random data the location of the transition does not depend on the depth or on the input dimension:

![[The number of parameters needed to fit random data is independent of depth]]

At the transition the fraction of unsatisfied examples jumps discontinuously:

![[The fraction of unsatisfied constraints jumps at the transition]]

Near the transition the Hessian of the loss is singular, with a gap and negative directions:

![[The Hessian near the transition has a gap and negative directions]]

The margins near the transition are power-law distributed:

![[The overlaps of a network near the transition are power-law distributed]]

The location of the transition is predicted from the stability of minima, under a conjecture about the curvature:

![[The second Hessian part has a finite fraction of negative directions]]

![[The dynamics does not get stuck in poor minima above the transition]]

On structured data the transition sits at a smaller number of parameters, and the test error has a cusp there:

![[The jamming transition on MNIST sits at a smaller number of parameters]]

![[The test error has a cusp at the jamming transition that early stopping erases]]

The shallow counterpart, where jamming is isostatic and the sphere class is recovered:

![[Shallow multilayer networks jam isostatically in the sphere universality class]]

## Evidence and limits

The evidence is numerical, on fully connected networks trained to global minima with the [[Hinge loss]]. The source locates the transition empirically, by decreasing the width at fixed depth until the network no longer fits the data, and reads the discontinuous jump of the fraction of unsatisfied examples off the data at asymptotically long learning times. The claim that the dynamics does not get stuck in poor minima is heuristic: it assumes that gradient descent with a proper initialization reaches a global minimum at large $N$, that the fraction of negative eigenvalues of the second part of the Hessian stays finite, which the source states as a conjecture and supports numerically for rectified linear units and hyperbolic tangent but does not prove, and that the spectrum of the second part of the Hessian has no finite density of zero eigenvalues. The argument also assumes the output stays sensitive to every weight, so that the effective number of degrees of freedom equals the number of parameters; the source checks this empirically for the rectangular networks it studies and calls for a test in a broader setting.

The identification of the gap exponent with the sphere universality class is tentative for the image data, where the source measures $\gamma = 0.25$ against $0.2$ for random data and is unsure whether the difference is significant. How the data structure affects the location of the transition is left open: for structured data $N^\star$ appears to scale sub-linearly with $P$, and predicting the curve $N^\star(P)$ remains a challenge. The results are for the hinge loss and, for random data, the cross-entropy loss, and for the depths, widths and loads the source tried.

## Relation to other ideas

The transition is a constraint-satisfaction view of [[Interpolation of the training data]]: the over-parametrized regime, above the transition, is where the network interpolates the data with zero loss, and the under-parametrized regime, below it, is where it cannot. The cusp of the test error at the transition is a feature of the hinge loss at a fixed number of steps and is erased by early stopping. The source's analysis explains why poor minima of the loss cannot be encountered in the over-parametrized regime. Near the transition the spectrum of the Hessian is singular, reminiscent of a critical behaviour.
