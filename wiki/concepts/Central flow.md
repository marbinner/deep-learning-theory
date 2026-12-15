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

**Central flow** is a continuous-time model of the trajectory taken by an optimizer that oscillates at the [[Edge of stability]]. [[cohen2025understanding]] introduce it for full-batch [[Gradient descent (definition)|gradient descent]] and extend the framework to adaptive optimizers; this page concerns the gradient descent central flow. Instead of describing the individual iterates, the flow describes their time average. The paper motivates it with the observation that once the sharpness reaches the threshold $2/\eta$, the iterates oscillate along the sharp Hessian directions while their average moves along the boundary of the stable set, where the [[Sharpness (definition)|sharpness]] is at most $2/\eta$. Classical [[Gradient flow (definition)|gradient flow]] admits no such oscillations and does not stay on that boundary, so it departs from the path that gradient descent takes.

## Intuition

At the edge of stability, a step of gradient descent can increase the loss locally while the loss still falls over long timescales. The iterates move back and forth across the boundary of the stable set, in directions where the Hessian eigenvalue exceeds $2/\eta$, and the oscillations are fast compared with the drift of their average. The central flow is written for that average: where the sharpness is strictly below $2/\eta$, the stable set has no boundary to constrain the motion and the central flow is ordinary gradient flow. On the boundary, the central flow is the gradient flow projected onto the tangent cone of the stable set. The projection removes the component of the negative gradient that would increase the sharpness beyond $2/\eta$, and keeps the rest.

[[The central flow with one unstable eigenvalue is a sharpness-penalized gradient flow]] makes the projection concrete when a single Hessian eigenvalue is at the threshold. The central flow is then gradient flow plus a penalty proportional to the gradient of the sharpness. The strength of the penalty is the variance of the oscillations along the top eigenvector, fixed by the condition that the sharpness does not increase along the averaged path. When progressive sharpening would push the sharpness above $2/\eta$ the penalty is positive and the averaged path stays on the boundary; when the motion would lower the sharpness the penalty vanishes and the flow leaves the edge of stability. The loss still decreases — the projected negative gradient has non-positive inner product with the gradient — and decreases no faster than along gradient flow, because part of the gradient is spent on the constraint rather than on lowering the loss.

## The smallest model that shows it

The smallest setting in which the central flow takes an explicit form is a loss at a point where the Hessian has [[One Hessian eigenvalue at the edge of stability|exactly one eigenvalue at the threshold]] $2/\eta$. Then the stable set is locally bounded by a single smooth hull of the sharpness, and projecting onto its tangent cone is a one-dimensional operation along the gradient of the sharpness. The resulting flow is stated in the result below.

![[The central flow with one unstable eigenvalue is a sharpness-penalized gradient flow]]

The derivation behind this result is the paper's one-unstable-eigenvalue argument in Section 3.2.1: write an iterate as its average plus a displacement along the top Hessian eigenvector, expand the loss to third order around the average (equivalently the gradient to second order in the displacement), and time-average. The average displacement vanishes, while the average of the gradient acquires a term proportional to the mean squared displacement times the gradient of the sharpness. Requiring the sharpness at the average to stay at $2/\eta$ fixes the mean squared displacement, and gives the variance in the display above. The paper calls this informal reasoning and does not claim it as a proof that gradient descent follows the flow. In the special case of a single top eigenvalue the calculation can be read through the paper's valley picture: gradient descent bounces between the valley walls while its time-averaged iterates move along the valley floor.

## Formal statement

The central flow itself is defined as a projected differential equation on the stable set. The paper treats this definition as the central object and proves two properties of the flow directly from convex analysis.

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

Below the stability threshold the central flow is [[Gradient flow (definition)|gradient flow]], and the proved rate bound [[The gradient descent central flow decreases the loss at least as slowly as gradient flow]] quantifies how the constraint slows it down. The central flow also differs from gradient flow in the other direction: it exists on the boundary of the stable set, where gradient flow does not remain, and it keeps the sharpness at the threshold instead of allowing it to rise beyond $2/\eta$. The [[The central flow with one unstable eigenvalue is a sharpness-penalized gradient flow|sharpness-penalized form]] connects the flow to the view that training implicitly penalizes sharpness: the projection onto the stable set acts as a sharpness regularizer whose strength is set by the oscillations.
