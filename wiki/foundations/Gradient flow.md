---
type: foundation
summary: "The continuous-time limit of gradient descent, in which the parameters follow the negative gradient of the training objective."
home: "[[Foundations]]"
prerequisites: ["[[Gradient descent]]"]
review: draft
---

> [!claim]
> Gradient flow is [[Gradient descent (definition)|gradient descent]] with the learning rate sent to zero, so that the parameters move against the gradient of the training objective at every instant. Along it, in a fully connected network with homogeneous activations, the difference between the squared incoming and outgoing weight norms of every unit is constant; under the squared loss the network's outputs on the training inputs move by a linear equation whose matrix is the [[neural tangent kernel]]; and in a homogeneous network trained with the exponential loss on a separable classification problem a smoothed normalized margin does not decrease.

**Gradient flow** is the continuous-time model of training. Instead of taking a step of a fixed size against the gradient, the parameters follow the differential equation that sets their velocity to minus the gradient at every instant. It is the object that many of the wiki's statements about training dynamics are stated for, and it is the limit dynamics of gradient descent as the learning rate goes to zero ([[boursier2025theoretical]], Section 3). The statements below are the facts that the rest of the wiki uses: a conservation law that the parametrization imposes on the flow, the equation that governs the outputs of a network, and what the flow selects on a separable problem. The flow on the space of parameter distributions, which shares the name and is a different object, is on [[Optimal transport and Wasserstein gradient flows]].

## Definition

The definition is a note of its own, because a result that holds for gradient flow names it as its algorithm.

![[Gradient flow (definition)]]

The right-hand side is minus the gradient of the training objective, so the velocity points in the direction in which the objective falls fastest. Time is measured in units of the learning rate: a gradient descent step of size $\eta$ is the Euler step $\theta_{t+1} = \theta_t - \eta \nabla_\theta \mathcal{L}(\theta_t)$, and gradient flow is the limit dynamics of gradient descent as $\eta \to 0$ ([[boursier2025theoretical]], Section 3). The flow and the iteration are often stated side by side, as they are for the margin results below.

Because the velocity is minus the gradient, the objective does not increase along the flow: the chain rule gives the identity that [[lyu2020gradient]] writes in the proof of its Lemma 5.1:

$$\frac{\mathrm{d}}{\mathrm{d}t} \mathcal{L}(\theta_t) = \bigl\langle \nabla_\theta \mathcal{L}(\theta_t), \dot\theta_t \bigr\rangle = -\bigl\lVert \nabla_\theta \mathcal{L}(\theta_t) \bigr\rVert^2 \le 0 .$$

So the objective falls at the rate of the squared gradient norm, and the flow cannot increase the training loss. A point at which the flow stops is a stationary point of the objective, and a stationary point need not be a minimum.

When the objective is not differentiable, as a ReLU network's is at the kinks of its activation, the gradient is replaced by Clarke's subdifferential and the equation by a differential inclusion that holds at almost every time ([[lyu2020gradient]], Section 3). [[Gradient flow (definition)|The definition]] states both cases; the statements below say which one they are in.

## Facts used in this wiki

**The weights of a unit stay balanced.** The first fact is a conservation law of the parametrization. In a fully connected network with homogeneous activations and no biases, the difference between the squared norm of the weights into a unit and the squared norm of the weights out of it does not change along the flow, whatever the data, the target or the initialization ([[du2018algorithmic]], Theorem 2.1). A network that starts with equal incoming and outgoing norms therefore stays that way, which is what makes *balanced* a property of the trajectory and not only of the starting point.

![[Gradient flow preserves the difference of the incoming and outgoing weight norms of a unit]]

The statement is exact only for the flow. With a positive step size the difference changes, and the experiments of [[du2018algorithmic]] on a three-layer ReLU network report it staying small rather than constant over 10,000 iterations. The layer-wise version, that the squared Frobenius norms of successive weight matrices differ by a constant, and the stronger matrix version for a linear layer, are in the remarks of the statement. It is the conservation law that [[Balancedness and conservation laws]] describes for deep linear networks, in the form it takes for any homogeneous activation.

**The outputs follow the tangent kernel.** The second fact is the equation that makes the flow analysable in a network. Under the squared loss, the outputs of any network on the training inputs evolve by a linear differential equation whose matrix is the network's tangent kernel at the current parameters ([[arora2019exact]], Lemma 3.1). The equation is exact at every width and every time; in the infinite-width limit the kernel matrix is constant in time, equal to its value at initialization.

![[Gradient flow on a network follows kernel gradient descent with its tangent kernel]]

When the kernel does not move, the model stays in what [[Lazy and rich regimes]] calls the lazy regime, and the flow is kernel gradient descent with a fixed kernel; the predictor that it reaches is the subject of [[A wide ReLU network trained by gradient flow is the neural tangent kernel regression predictor]]. When the kernel moves, the same equation is the starting point for the statements about feature learning that [[Lazy and rich regimes]] collects.

**The margin does not decrease.** The third fact is what the flow selects on a separable classification problem. In a homogeneous network trained with the exponential loss, a smoothed version of the normalized margin is non-decreasing once the training loss is below a threshold, and the parameters grow without bound ([[lyu2020gradient]], Theorem 4.1).

![[Gradient flow increases the smoothed normalized margin on a homogeneous network]]

The statement is about the smoothed margin, which differs from the normalized margin by a term that vanishes as the parameter norm grows, and it says nothing about the first phase of training, before the loss is small ([[lyu2020gradient]], Theorem 4.1). That every limit point of the normalized parameters is along a Karush–Kuhn–Tucker point, rather than only that the margin increases, is the statement [[Gradient flow on homogeneous networks converges to a KKT point of the maximum-margin problem]].

## Where it is used

- [[Gradient descent]] is the iteration whose limit this is; its stability threshold and its behaviour above the threshold are properties of the discrete iteration, which this page does not describe.
- [[Balancedness and conservation laws]] is the account of the conservation law above: the rescaling symmetry of a product of weight matrices, the quantities it leaves constant, and the use of those quantities in the convergence theory of deep linear networks.
- [[Learning dynamics of deep linear networks]] tracks exact trajectories of gradient flow, in which the singular modes of the data are learned one after another.
- [[Implicit bias of homogeneous networks]] collects what the flow selects when the training loss has no finite minimizer: the margin results above are its statements for gradient flow.
- [[Neural tangent kernel]] is the kernel in the second fact, and the framework that turns the exact equation into a solvable linear model when the kernel does not move.
- [[Grokking]] is the phenomenon that [[boursier2025theoretical]] explains by a flow with a small weight decay in two timescales: the unregularised flow reaches a stationary manifold, and a slower Riemannian flow along it reduces the parameter norm.
- [[Backward error analysis of gradient descent]] uses the flow of a modified loss to describe what the discrete iteration does at a finite step size.
- [[Stochastic gradient flow]] is the counterpart in which each example is active for a random interval; it is the continuous-time limit of stochastic gradient descent and not of the full-batch iteration.
