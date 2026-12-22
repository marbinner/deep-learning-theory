---
type: concept
summary: "Permutation and rescaling symmetries, and the degenerate directions they create."
home: "[[Optimization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A transformation of the parameters that leaves the training loss unchanged carries every minimum of the loss to a set of minima of the same value, so a continuous symmetry makes the set of minima extended and flat along its directions, while a finite one, such as the permutation of the hidden units, leaves the minima isolated.

**Symmetries of the loss landscape** are the transformations of the parameters of a network that leave its training loss unchanged: rescalings of the hidden layer against the next, permutations of the hidden units, and the larger groups that the equivariance of the activation function allows. They matter because the loss cannot see them: every parameter in one orbit of a symmetry gives the same value of the loss, so the set of minima of an overparameterized network is never a set of isolated points but a union of orbits, and the directions that a symmetry moves are flat directions of the loss along which the gradient vanishes. This page collects what is known about these directions: which groups act as symmetries and how large their orbits are, what the invariance of the loss says about the gradient and about the quantities that [[Gradient flow (definition)|gradient flow]] conserves, and what the flat directions have to do with the mode connectivity that has been measured empirically. The subject sits between the geometry of the loss landscape and the [[Implicit bias of gradient descent|implicit bias]] of the optimizer: the symmetry fixes where the minima are, and the algorithm decides which of them training reaches.

## Intuition

A network computes a function of its input, and the loss compares that function with the labels; many different parameter vectors compute the same function, or compute functions that the loss cannot tell apart. The simplest example is a product of two layers: scaling one weight matrix by $\vartheta$ and its neighbour by $\vartheta^{-1}$ leaves every product of weights, and so the output and the loss, unchanged. The parameters that one symmetry moves from a given point form its [[Orbit of a group action on the parameter space|orbit]], and the orbit of a minimum is a set of minima: [[A symmetry of the loss carries its critical points to other critical points]]. When the group is continuous, as the rescalings are, the orbit is a continuum of minima joined to each other, and the loss is flat along it: this is a degenerate direction of the landscape, a direction in which moving costs nothing. When the group is finite, as the permutation group of the $m$ hidden units is, the orbit is a finite set of points, and the minima it carries one minimum to are isolated from each other even though their loss is the same.

The flat direction is also a direction in which the gradient vanishes at a minimum, and this is what makes the symmetry felt during training. The gradient of the loss is orthogonal to the orbit at every point, not only at a minimum: moving along a symmetry changes nothing, so there is no slope to climb ([[zhao2023symmetries]], Proposition 3.4). Gradient descent moves against the gradient, so it never moves along a symmetry direction on its own; where the parameters start along those directions decides which point of the orbit training ends at. For [[Gradient flow (definition)|gradient flow]] the source goes further: each element of the Lie algebra of the symmetry group gives a [[Conserved quantity|conserved quantity]], a function of the parameters that the flow leaves constant, and the value of the conserved quantity at initialization says which part of the flat minimum the flow explores ([[zhao2023symmetries]], Section 5).

## The smallest model that shows it

The smallest model that shows a continuous symmetry is the two-layer linear network, the network $f(x) = U V x$ with one hidden layer of $m$ units, no bias, and the squared-error loss, where $U$ has one row per hidden unit and $V$ one row per input coordinate, as in the source's Example 3.2. Its symmetry group is a subgroup of the group of invertible $m \times m$ matrices, acting by $U \mapsto U \vartheta^{-1}$, $V \mapsto \vartheta V$ for an invertible $\vartheta$: the composite map $U V$ is unchanged, so the loss is unchanged for every data set ([[zhao2023symmetries]], Section 3.3, Example 3.2). The orbit of a pair $(U, V)$ is $m^2$-dimensional when $m \le \max(d, c)$, where $d$ and $c$ are the input and output dimensions, and $m(d+c) - dc$ when $m \ge \max(d, c)$, the table of [[zhao2023symmetries]] (Theorem 3.3); for the smallest interesting case $m = 2$, $d = c = 1$ the orbit is the set of pairs with the same product $U V$, a hyperbola in the plane of $(U, V)$.

The same network with the identity activation replaced by ReLU shows the discrete side. The permutation of the $m$ hidden units, which permutes the columns of $U$ and the rows of $V$, leaves the network function unchanged, so it is a symmetry of the loss; but the permutation group is finite, its orbits are finite sets of parameter vectors, and the source notes that it "does not imply the presence of flat minima" ([[zhao2023symmetries]], Section 3.3). A homogeneous activation such as ReLU or LeakyReLU does have a continuous symmetry, the positive rescalings of the $m$ hidden coordinates by a vector $\rho$ of positive entries, acting by $U \mapsto U \vartheta^{-1}$, $V \mapsto \vartheta V$ where $\vartheta$ is the diagonal matrix of $\rho$; its orbit through a generic pair is $m$-dimensional when $m \le \max(d, c)$ and $\max(d, c)$-dimensional when $m \ge \max(d, c)$ ([[zhao2023symmetries]], Example 3.3 and Theorem 3.3). This is the rescaling symmetry of [[Rescaling symmetry]] and of [[Balancedness and conservation laws]], and it is the symmetry that the conserved quantity of the layer imbalance measures.

## Formal statement

The three statements below are the spine of the subject: the invariance of the loss under a group action, the orbit that a minimum is carried to, and the conserved quantity that each element of the Lie algebra of the group gives.

![[Loss invariant under a group action on the parameters]]

![[A symmetry of the loss carries its critical points to other critical points]]

![[Conserved quantity]]

The conserved quantity of a symmetry is the inner product of the parameters with their image under the infinitesimal action, $Q_M(\theta) = \langle \theta, M \cdot \theta \rangle$ for $M$ in the Lie algebra; for a linear two-layer network the symmetric part gives the conservation of the difference of the two Gram matrices $V V^\top - U^\top U$, component by component ([[zhao2023symmetries]], Example 5.2), and for a homogeneous activation the diagonal of $V V^\top - \kappa U^\top U$, where $\kappa$ is the degree of homogeneity (Example 5.3). An antisymmetric generator, such as a rotation, gives no conserved quantity of this form: the flow curves satisfy a differential equation instead, the cancellation of the angular momenta of the rows of $U$ and of the columns of $V$ ([[zhao2023symmetries]], Theorem 5.2 and Section 5).

## Evidence and limits

The evidence for the framework is mostly the source itself and the exact solutions of the deep linear network. [[saxe2013exact]] found, already before the framework was written, the scaling symmetry of the strength of a connectivity mode — one scalar weight multiplied by a positive number and the next divided by it — and the conserved quantity that it gives for the three-layer linear network and for every deeper network: the difference of the squares of the strengths of two successive modes ([[saxe2013exact]], Section 1.3 and Section 2); [[arora2019convergence]] built its convergence proof on the same conserved quantity, as approximate balancedness, and the margin results of [[lyu2020gradient]] rest on the rescaling of a homogeneous network, the normalized margin dividing the smallest margin by $\lVert \theta \rVert^{L}$, $L$ the depth of the network. On the empirical side, the source reports that the value of the conserved quantity at initialization correlates with the convergence rate in two-layer networks of linear, ReLU, tanh and sigmoid activations, and with the eigenvalues of the Hessian at the minimum in a linear two-layer network ([[zhao2023symmetries]], Appendices G and H), and that an ensemble built by the group action keeps the accuracy of the single model and improves robustness under FGSM attacks (Appendix I).

The limits are the ones the source states. The conserved quantities are exact for gradient flow; under discrete gradient descent they drift, bounded by the square of the learning rate in the two-layer linear case, and the source's experiments show the drift growing with the step size (Section 5 and Appendix E). The derivation of a conserved quantity from the infinitesimal action fails for antisymmetric generators such as rotations, which leave only a differential equation (Section 5 and Theorem 5.2). The nonlinear, data-dependent symmetries of Section 4 are guaranteed to leave the loss unchanged only for a batch of one example (Section 7). And the framework does not determine which point of the flat minimum training reaches: it says the value of the conserved quantity at initialization bounds how much of the minimum gradient flow explores ([[zhao2023symmetries]], Section 6). The relation between the conserved quantities and generalization is left open by the source itself (Section 6).

The permutation symmetry makes no flat directions, but it shapes the loss near zero weights. If a layer is smooth and a unit with zero weights has zero gradient, the symmetry forces the leading term of the layer at small weights into one form, the same quadratic form for every unit.

![[A layer with permutable units is a quadratic form in them at small weights]]

A symmetry of the loss is not yet a symmetry of training. Rescaling two layers against each other leaves the loss unchanged, but a gradient step from the rescaled weights is not the rescaled step. For permutations and rotations of the hidden units that leave the loss unchanged it is. If the law of the training steps commutes with a group in this way, the orbits themselves follow a process of their own: [[The orbit of a Markov process with a symmetric transition law is a Markov process]]. How small a state this gives, and what is known when the symmetry is not exact, is on [[Closure of training on a small state]].

The connection to mode connectivity is real but partial. [[garipov2018loss]] and [[draxler2018essentially]] report curves of nearly constant loss between independently trained networks, and [[draxler2018essentially]] is careful to say that its paths connect minima "not related to each other via known loss-conserving operations like rescaling" (Section 1), so the flat paths it finds are not the orbits of a symmetry. [[garipov2018loss]] notes in turn that for convolutional ReLU networks without batch normalization one can construct "trivial" connecting curves that "merely exploit redundancies in the parametrization" (Appendix A.8), which are symmetry orbits in disguise: scaling every layer's weight matrix by $r$ and the $i$-th bias by $r^i$ scales the logits by $r^{L}$, $L$ the number of layers, and leaves the predicted labels unchanged. And [[freeman2016topology]] shows the discrete side: for a single-hidden-layer ReLU network the level sets are disconnected in general, the counterexample being two bisecting configurations whose connecting path must pass through a rank-one weight matrix (Section 2.3.1), while the energy gap of the connecting path vanishes as the width grows (Theorem 2.4 and Corollary 2.5), which is [[A single-hidden-layer ReLU network is asymptotically connected]].

## Relation to other ideas

- **[[Rescaling symmetry]]** is the symmetry this page's smallest model is built from; [[Balancedness and conservation laws]] works out its conserved quantity, the layer imbalance, and its effect on the learning dynamics of a [[Deep linear network|deep linear network]].
- **[[Implicit bias of gradient descent]]** is the question the symmetries leave open: the flat minimum is a set, and the optimizer selects within it. The margin results of [[lyu2020gradient]] and the nuclear-norm results of [[gunasekar2017implicit]] and [[arora2019implicit]] are statements about that selection.
- **[[Mode connectivity]]** is the empirical observation that minima are joined by low-loss curves; the symmetry orbits are the exact, continuous version of what the curves approximate, and the paths that are not orbits are a different phenomenon.
- **[[Critical points and saddle points]]** and the planned page **[[Loss landscape]]**: a symmetry direction is a degenerate direction of the Hessian at a minimum, the tangent space to the orbit being contained in its kernel, which is why the minima of a symmetric network are never strict.
- **[[Conserved quantity]]** and **[[Stationary manifold of a loss]]**: the conserved quantities are the coordinates along the flat minima, and the stationary manifold is the set they parameterize; the source's Appendix H relates the value of the conserved quantity to the eigenvalues of the Hessian at the minimum.
- **[[Equivariant networks]]**, planned on the Architectures hub, is the mirror image: there the symmetry is built into the architecture and acts on the function, while here the symmetry is a redundancy of the parameterization of a fixed architecture.

> [!notation]
> - $U$ — the output weight matrix of the two-layer linear network of the smallest model: one row per hidden unit, so $m$ rows.
> - $V$ — the input weight matrix of the same network: one row per input coordinate, so $d$ rows.
> - $\vartheta$ — an element of the group $G$; it acts on the parameters, and $\vartheta \cdot \theta$ is the parameter it moves $\theta$ to.
> - $G$ — a group of invertible transformations of the parameter space; its elements act on the parameters.
> - $M$ — an element of the Lie algebra of the symmetry group: an infinitesimal symmetry, which gives the conserved quantity $Q_M(\theta) = \langle \theta, M \cdot \theta \rangle$.
> - $\kappa$ — the degree of homogeneity of the activation.
> - $\rho$ — a vector of positive numbers: the rescaling of the homogeneous activation.
> - $c$ — the output dimension, the number of entries of a label $y$.
> - $r$ — the scaling factor of the trivial connecting curves of [[garipov2018loss]]: every layer's weight matrix is multiplied by it and the biases by its powers.
