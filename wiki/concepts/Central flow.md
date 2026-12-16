---
type: concept
summary: "A differential equation for the time-averaged path of gradient descent at the edge of stability."
home: "[[Training dynamics]]"
prerequisites: ["[[Edge of stability]]"]
frameworks: []
models: []
explains: ["[[Edge of stability]]"]
status: partial
review: draft
---

> [!claim]
> The central flow of gradient descent is a differential equation for the time-averaged path of full-batch gradient descent at the edge of stability: it follows gradient flow where the sharpness is below two over the step size, and on the boundary it projects out the part of the negative gradient that would raise the sharpness above it. The loss decreases monotonically along the central flow, at least as slowly as along gradient flow. In experiments on six architectures the central flow tracks the time-averaged trajectory, the oscillations and the loss curve, though its derivation is heuristic and the approximation degrades at large step sizes, with non-smooth components and at large spikes.

**Central flow** is a continuous-time model of the trajectory taken by an optimizer that oscillates at the [[Edge of stability]]. [[cohen2025understanding]] introduce it for full-batch [[Gradient descent (definition)|gradient descent]] and extend the framework to adaptive optimizers; this page concerns the gradient descent central flow. Instead of describing the individual iterates, the flow describes their time average. The paper's reason for it is that the fine-grained trajectory of an oscillatory optimizer is hard to analyze while its time average is tractable. The paper reads the edge of stability as the gradient descent trajectory making contact with the boundary of the stable region, where the [[Sharpness (definition)|sharpness]] is at most $2/\eta$, and then sliding along the boundary. [[Gradient flow (definition)|Gradient flow]] follows gradient descent so long as the sharpness stays below $2/\eta$; once the sharpness reaches $2/\eta$, gradient descent departs from the gradient flow trajectory and takes a different path.

```figure
id: central-flow-inside-the-stable-set
title: Below the threshold the central flow is gradient flow; on the boundary it moves along the boundary
about: A schematic of the definition of the [[Central flow of gradient descent]]: the shaded region is the stable set, and its upper edge is where the sharpness reaches two over the step size. The arrow that starts on that edge is the central flow on the boundary, moving along the edge; the arrow inside the region is ordinary gradient flow, as the Intuition section of the article says. The picture is drawn for the idea and its numbers measure nothing.
frame: 0 .. 12 | 0 .. 4.6
region: (0.6, 0.5) (11.4, 0.5) (11.4, 2.1) (0.6, 3.7) | | grey
line: (0.6, 3.7) (11.4, 2.1) | the boundary of *S*η | above
arrow: (1.7, 3.526) (4.3, 3.144) | the central flow | above
arrow: (3.2, 1.5) (5.8, 1.0) | gradient flow | below
text: (6.0, 4.15) | λmax > 2/η
text: (1.0, 0.85) | λmax < 2/η
```

## Intuition

At the edge of stability, a step of gradient descent can increase the loss locally while the loss still falls over long timescales. The iterates move back and forth across the boundary of the stable set, in directions where the Hessian eigenvalue exceeds $2/\eta$, and the oscillations are fast compared with the drift of their average. The central flow is written for that average: where the sharpness is strictly below $2/\eta$, the stable set has no boundary to constrain the motion and the central flow is ordinary gradient flow. On the boundary, the central flow is the gradient flow projected onto the tangent cone of the stable set. The projection removes the component of the negative gradient that would increase the sharpness beyond $2/\eta$, and keeps the rest.

[[The central flow with one unstable eigenvalue is a sharpness-penalized gradient flow]] makes the projection concrete when a single Hessian eigenvalue is at the threshold. The central flow is then gradient flow plus a penalty proportional to the gradient of the sharpness. The strength of the penalty is the variance of the oscillations along the top eigenvector, fixed by the condition that the sharpness does not increase along the averaged path. When progressive sharpening would push the sharpness above $2/\eta$ the penalty is positive and the averaged path stays on the boundary; when the motion would lower the sharpness the penalty vanishes and the flow leaves the edge of stability. The loss still decreases — the projected negative gradient has non-positive inner product with the gradient — and decreases no faster than along gradient flow, because part of the gradient is spent on the constraint rather than on lowering the loss.

## The smallest model that shows it

The setting in which the paper first writes the flow out is a loss at a point where the Hessian has [[One Hessian eigenvalue at the edge of stability|exactly one eigenvalue at the threshold]] $2/\eta$. There the stable set is locally bounded by a single smooth hull of the sharpness, and projecting onto its tangent cone is a one-dimensional operation along the gradient of the sharpness. The resulting flow is stated in the result below. The paper's general case, with any number of eigenvalues at the threshold, is equally explicit through the covariance of the oscillations and the semidefinite complementarity problem it solves (Section 3.2.2).

![[The central flow with one unstable eigenvalue is a sharpness-penalized gradient flow]]

The derivation behind this result is the paper's one-unstable-eigenvalue argument in Section 3.2.1: write an iterate as its average plus a displacement along the top Hessian eigenvector, expand the gradient to second order in the displacement (the third-order term of the loss of eq. 5), and time-average. The average displacement vanishes, while the average of the gradient acquires a term proportional to the mean squared displacement times the gradient of the sharpness. Requiring the sharpness at the average to stay at $2/\eta$ fixes the mean squared displacement, and gives the variance in the display above. The paper calls this informal reasoning and does not claim it as a proof that gradient descent follows the flow. In the special case of a single top eigenvalue the calculation can be read through the paper's valley picture: gradient descent bounces between the valley walls while its time-averaged iterates move along the valley floor.

## Formal statement

The central flow itself is defined as a projected differential equation on the stable set. The paper proves two properties of the flow from properties of Euclidean projection onto a convex cone.

![[Central flow of gradient descent]]

The definition is the projection formulation, Definition 5 of Appendix A.2.3. The paper also gives an equivalent formulation as an ordinary differential equation whose vector field is determined by a semidefinite complementarity problem for the covariance of the oscillations (Definition 4), and proves the two formulations equivalent. Below the stability threshold the definition reduces to gradient flow; on the boundary with one active eigenvalue the tangent cone is a half-space and the flow is gradient flow plus the sharpness penalty above.

The two proved properties say that the flow is a descent flow and that it is slowed by the constraint.

![[The loss decreases monotonically along the gradient descent central flow]]

![[The gradient descent central flow decreases the loss at least as slowly as gradient flow]]

The monotonic decrease follows from the orthogonality of the projection to its residual, which gives $\frac{\mathrm{d}\mathcal{L}}{\mathrm{d}t}=-\eta\lVert\mathrm{proj}[-\nabla\mathcal{L}]\rVert^{2}\le 0$; the rate bound follows from the fact that projection onto a convex cone does not increase the norm. They are properties of the central flow as defined, and do not by themselves show that iterates of gradient descent follow it. The empirical statement that gradient descent tracks the flow is [[The central flow tracks the time-averaged trajectory of gradient descent at the edge of stability]].

There is also a formal derivation of the flow as a limit of gradient descent, in a different regime. [[berthier2026multiple]] assumes that the loss is a sharp valley with a vanishing perturbation and derives the central flow as the leading-order slow-timescale dynamics using the method of multiple scales. The result is formal and the author calls it a conjecture with strong supporting evidence rather than a theorem.

![[Gradient descent in a sharp valley converges formally to the central flow]]

## Evidence and limits

The evidence that gradient descent follows the central flow is numerical. [[cohen2025understanding]] runs full-batch gradient descent on a convolutional network, a ResNet, a Vision Transformer, an LSTM, a sequence Transformer and a Mamba model, on a subset of [[CIFAR-10]] and a synthetic sorting task, with [[Squared loss|squared loss]] and [[Cross-entropy loss|cross-entropy loss]], and compares the iterates with a discretization of the central flow from the same start.

![[The central flow tracks the time-averaged trajectory of gradient descent at the edge of stability]]

The paper reports that the central flow stays far closer to the weight-space trajectory than the gradient flow baseline, matches the covariance of the oscillations, and predicts the time-averaged training loss and squared gradient norm curves. The limits are those the paper states. The derivation of the flow from gradient descent is informal, and its accuracy is a claim supported by these experiments rather than a proved approximation. The approximation degrades as the learning rate grows large and higher-order terms matter, with non-smooth components such as ReLU or max pooling, and at large spikes; it is generally more accurate for squared loss than for cross-entropy loss. The experiments are for deterministic full-batch gradient descent, without stochasticity or momentum, and on small networks and datasets because discretizing the central flow is computationally costly. [[berthier2026multiple]] gives a formal multiple-scales derivation under the sharp-valley assumption that the loss decomposes as $f=g+\varepsilon h$ with $\varepsilon\to0$; the method is formal and does not prove convergence or bound the remainder.

## Relation to other ideas

The central flow is a model of the trajectory in the [[Edge of stability]], and its starting point is [[Progressive sharpening]]: the sharpness rises until it reaches $2/\eta$, where the stable set starts to constrain the motion. [[damian2023self]] explains why the sharpness stays near the threshold through [[Self-stabilization]] and proves that gradient descent tracks projected gradient descent on the set where the sharpness is at most $2/\eta$ and the gradient has no component along the top Hessian eigenvector ([[Gradient descent tracks projected gradient descent at the edge of stability]]). Cohen et al. say they have nearly rederived the Damian et al. result in a simpler, non-rigorous manner, and that their flow differs slightly from the Damian et al. constrained trajectory beyond being continuous rather than discrete: the stable region of Damian et al. requires also that the loss be directionally minimized along the top Hessian eigenvector, a condition the central flow does not use (Section 3.2).

Below the stability threshold the central flow is [[Gradient flow (definition)|gradient flow]], and the rate bound [[The gradient descent central flow decreases the loss at least as slowly as gradient flow]] holds with equality there. Where the projection is not the identity the bound says that the loss falls no faster than under gradient flow, because part of the gradient is projected out. The central flow also differs from gradient flow at the edge of stability: on the boundary of the stable set it projects out the part of the negative gradient that would raise the sharpness above $2/\eta$, and so keeps the sharpness there, while gradient flow lets the sharpness rise. The [[The central flow with one unstable eigenvalue is a sharpness-penalized gradient flow|sharpness-penalized form]] says that the oscillations act as an implicit sharpness penalty whose strength is the variance of the oscillations.
