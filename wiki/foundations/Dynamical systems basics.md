---
type: foundation
summary: "Fixed points, stability and attractors of an iterated map or a flow."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> A dynamical system in this wiki is an iterated map or a flow on a state, and the questions the pages of this wiki ask of it are the same three: where do the trajectories go, are the states they settle at fixed points, and is such a fixed point stable under a small change of the state. For an iterated map the question is the eigenvalues of the Jacobian of the map at the fixed point, inside the unit circle; a random network is a flow, and its stability is stated on the eigenvalues of its stability matrix instead, as the note on linear stability says. Gradient descent is an iterated map whose fixed points are the critical points of the loss, a Hopfield network is a map that descends an energy, and a random network is a flow whose fixed point loses stability to chaos when its local-perturbation stability condition fails.

**Dynamical systems** are the mathematics of states that evolve in time under a rule that does not depend on the time itself. Many of the objects of this wiki are dynamical systems: [[Gradient descent (definition)|gradient descent]] is an iterated map on the parameters, a trained or untrained network at initialization is a flow or an iterated map on the activations, a [[Hopfield network]] is a map on the states that descends an energy, and a random recurrent network is a flow on the local fields. The questions asked of them are the same everywhere — where the trajectories go, what the states they settle at are, and whether those states hold under a small change of the state — and this page states the vocabulary the rest of the wiki uses for them: the [[Fixed point]], its [[Linear stability of a fixed point|linear stability]], its [[Basin of attraction]], and the [[Largest Lyapunov exponent]] that measures the separation of nearby trajectories.

The page is short and self-contained: the definition, the facts the rest of the wiki uses, and where they are used. It carries no original result; the statements it shows are quoted from the papers it names, and the connections between them are this page's own.

## Definition

A **dynamical system** is a state $u$ evolving under a rule that advances it in time. Two forms cover the systems of this wiki. An **iterated map** is a sequence of states $u_{t+1} = F(u_t)$, one step of the map $F$ per step of time; gradient descent is of this form, with the state the parameters. A **flow** is a state obeying a differential equation $\mathrm{d}u/\mathrm{d}t = f(u)$; the local fields of a random recurrent rate network follow one. The two are related: one step of a flow with step size $\eta$ is the map $u + \eta f(u)$ up to an error of order $\eta^2$, so gradient descent with a small learning rate is approximated by a flow, which is what the pages on [[Stochastic gradient descent]] say.

A [[Fixed point]] is a state the rule leaves where it is. A trajectory that starts at a fixed point stays there forever, so a fixed point is what a system that settles has settled at. The question of whether a nearby trajectory returns to it is its stability, and the first answer is the linear one: the rule near the fixed point is approximated by its linearization, the Jacobian of the map at it, and the eigenvalues of that matrix decide the fate of a small perturbation — all inside the unit circle for an iterated map, all with negative real part for a flow, and the perturbation decays in either case. This is the [[Linear stability of a fixed point|linear stability]] of the fixed point, and it is the criterion the statements on this wiki apply, from the stability of the fixed point of a random recurrent network to the stability of a critical point of a loss under gradient descent.

The set of states that flow into a fixed point is its [[Basin of attraction]]. A system can also settle to an orbit that is not a point, a limit cycle, or to a state that neither settles nor separates, a [[Chaotic dynamics|chaotic state]]; the last is measured by the [[Largest Lyapunov exponent]], the exponential rate at which an infinitesimal perturbation of the state grows. In the models the source computes, a positive exponent is chaos, a negative one stability at the linear level, and the boundary between the stable and the chaotic phase is where the exponent changes sign.

## Facts used in this wiki

**The fixed point of a random recurrent network loses stability to chaos when the gain-weighted derivative matrix exceeds one.** The transition from a stable fixed point to [[Chaotic dynamics|chaos]] in a random recurrent rate network is the linear-stability criterion applied to the network: the fixed point is stable against local perturbations when every eigenvalue of the stability matrix $M = g^2 \langle (\varphi')^2 \rangle$ lies below one, and in the models the source solves the crossing of one is the transition to chaos.

![[The fixed point of a random recurrent rate network loses stability to chaos when the gain-weighted derivative matrix exceeds one]]

**A self-normalizing network has an attracting fixed point.** With the SELU constants and the weight moments restricted to the paper's domain, the layer-to-layer map of the mean and the variance of the activations of a [[Self-normalizing feed-forward network]] has a stable and attracting fixed point, proved with the Banach fixed-point theorem: the Jacobian of the map on its domain has its largest singular value below one, so the map contracts and every point of the domain converges to the fixed point.

![[A self-normalizing network has an attracting fixed point]]

**Gradient descent converges to a local minimizer almost surely.** Gradient descent on a twice continuously differentiable objective with a Lipschitz gradient, from an initialization whose distribution is absolutely continuous, with a constant step size below one over the smoothness constant, converges to a strict saddle with probability zero; if all its saddle points are strict and countable, then when its iterates converge at all they converge to a local minimizer with probability one. The proof is the stable manifold theorem applied to the map of one step: at a strict saddle the set of initializations that converge to it — its basin of attraction — has measure zero.

![[Gradient descent converges to a local minimizer almost surely]]

**The modern Hopfield update converges globally to a stationary point of its energy.** The state of a modern Hopfield network under the update rule of Ramsauer et al. converges in energy from every initialization, and all its limit points are stationary points of the energy; the paper does not assert that the state itself converges, only that it does when the stationary points at the limit energy are finite.

![[The modern Hopfield update converges globally to a stationary point of its energy]]

## Where it is used

**Signal propagation and the edge of chaos.** The pages on [[Signal propagation at initialization]] and the [[Edge of chaos]] follow the variance and the correlation of an input through the layers of a random network as iterated maps, and ask whether their fixed points are stable: the stretch factor is the slope of the correlation map at complete correlation, and its value one is the boundary between the ordered phase, in which the map is stable at complete correlation, and the chaotic phase, in which it is not. The depth scales of those pages are the rates of the linearization about the fixed point.

**Chaos in recurrent networks.** The page on [[Chaos in recurrent networks]] is the same linearization applied to the flow of a random recurrent rate network: the stability matrix of the fixed point, its eigenvalues crossing one, and the [[Largest Lyapunov exponent]] that measures the separation of nearby trajectories in the chaotic phase.

**Optimization.** The pages on [[Gradient descent]], [[Critical points and saddle points]] and [[Self-stabilization]] treat gradient descent as an iterated map on the parameters. Its fixed points are the critical points of the loss, their stability is the linear stability of the map at them, and the questions of the pages — which critical points gradient descent converges to, and from which initializations — are the questions of basins of attraction. The stable manifold theorem, applied to the map of one step, is what makes the escape from strict saddles a measure-zero event.

**Associative memories.** The page on the [[Hopfield network]] reads retrieval as the descent of an energy by an iterated map, whose energy converges and whose limit points are stationary points of that energy; the stored patterns are the fixed points with their basins of attraction.

**Continuous-time models of training.** The pages on [[Stochastic gradient descent]] and on stochastic differential equation approximations of it replace the discrete updates by a flow, and the stability of the training trajectory is the stability of a fixed point of that flow.

## Relation to other ideas

The vocabulary of this page is the vocabulary of the pages that use it, and the wiki states each application with its own statements rather than re-proving the theory here. The two forms of the linear-stability criterion — eigenvalues inside the unit circle for a map of one step, eigenvalues with negative real part for a flow — are the same condition on the two discretizations of the same idea; this is this wiki's reading of the criterion, as the note on linear stability says, not a sentence of any source. The criterion is stated for the flow of a random network in [[Linear stability of a fixed point]]; the note on [[Basin of attraction]] defines the basin of a critical point of gradient descent, whose fixed points are its critical points, and the stable manifold theorem of its source is what makes the escape from a strict saddle a measure-zero event.