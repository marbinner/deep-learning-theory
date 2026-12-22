---
type: concept
summary: "Quantities that gradient flow conserves because of symmetries of the parametrization."
home: "[[Training dynamics]]"
prerequisites: ["[[Learning dynamics of deep linear networks]]"]
frameworks: []
models: ["[[Deep linear network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A product of weight matrices can be rescaled layer by layer without changing the function it computes, and that symmetry leaves quantities of the weights constant along [[gradient flow (definition)|gradient flow]]; the most important of them is the difference of the Gram matrices of successive layers, which is zero exactly when the weights are balanced.

A [[deep linear network (definition)|deep linear network]] computes a product of weight matrices, and the same product is the output of infinitely many weight configurations: multiply one matrix by any invertible matrix and divide its neighbour by the same matrix. The loss does not see the difference. These [[rescaling symmetry|rescalings]] are the simplest continuous symmetries of a network's parameter space, and they have a consequence for training: the directions they move the parameters are directions in which the loss is flat, so gradient flow does not move along them, and the quantities that tell the parameters apart along them — the **conserved quantities** — do not change with time. The first exact solutions of deep linear network dynamics already used one: the difference of the squared lengths of the two halves of a [[connectivity mode]], constant along the flow ([[saxe2013exact]]). The general account is due to [[zhao2023symmetries]], who derive a conserved quantity from each infinitesimal rescaling symmetry and show that the conserved quantities give coordinates along the flat minima the symmetries create.

The conserved quantities are not only of interest in their own right. Balancedness — the condition that every weight matrix has the same non-zero singular values as its neighbours ([[approximate balancedness|Approximate balancedness]]) — is the statement that the matrix version of the conserved quantity, the difference of the two Gram matrices of successive layers, is zero. It is the condition under which the convergence theory of deep linear networks works ([[arora2019convergence]]), and it is preserved along the trajectory when it holds at initialization, because gradient flow conserves it. This page collects the symmetry, the conservation law it gives and what both are used for; the exact solutions that run along the conservation law are on [[Learning dynamics of deep linear networks]], and the convergence guarantee that needs balancedness is on [[Gradient descent on a deep linear network converges at a linear rate under approximate balancedness and a deficiency margin]].

## Intuition

Write the product of the weight matrices of a [[deep linear network (definition)|deep linear network]] as $W^{(L)} \cdots W^{(1)}$. Insert any invertible matrix $A$ between two successive factors:

$$W^{(L)} \cdots W^{(l+1)} \, A \, A^{-1} W^{(l)} \cdots W^{(1)} = W^{(L)} \cdots W^{(1)} .$$

> [!notation]
> - $A$ — any invertible matrix; it is inserted between two successive weight matrices and its inverse divides the next factor, leaving the product unchanged.

The function computed by the network, and with it the loss on any data, is unchanged, while the weight matrices have moved. The set of weight configurations that compute the same function is therefore not a set of isolated points but a continuum: a [[rescaling symmetry]] makes the minima of the loss extend into flat directions, one for each way the factors can be rescaled against each other.

Gradient flow moves against the gradient of the loss. Along a direction in which the loss does not change, the gradient has no component, so the flow does not move there: the trajectory stays in one leaf of the continuum set by the symmetry. The quantity that labels the leaf — which rescaling the initialization happened to choose — is therefore constant in time. That is a [[conserved quantity]], and every conserved quantity of this kind comes from a symmetry of the loss, in the same way that a conserved quantity of a physical system comes from a symmetry of its energy.

For a [[deep linear network (definition)|deep linear network]] with $L = 2$ the leaf is labelled by the difference of the two Gram matrices of the two layers. On the decoupled initialization of Section 1.3, at initialization one layer may be much longer than the other; the flow then grows both towards the product the data asks for, but for the scalar projections $a=a^\alpha\cdot g^\alpha$ and $b=\beta^\alpha\cdot g^\alpha$ of each mode the difference $a^2-b^2$ never changes, and the trajectory follows the hyperbola of that difference until it reaches the hyperbola of fixed points ([[saxe2013exact]], Section 1.3). The same statement for all layers at once is that the difference of the Gram matrices of successive layers is constant: at zero it is [[approximate balancedness|balancedness]], and balancedness is preserved by the flow.

## The smallest model that shows it

Take a two-layer [[deep linear network (definition)|deep linear network]] with whitened inputs and one singular mode of strength $s$, with the two halves of the mode written as the scalars $a$ and $b$ along a shared direction. The gradient flow of the squared error is

$$\frac{\mathrm{d}}{\mathrm{d}t} a = b \, (s - ab), \qquad \frac{\mathrm{d}}{\mathrm{d}t} b = a \, (s - ab) ,$$

up to a time rescaling by the learning rate ([[saxe2013exact]], Eq. (8)). The rescaling $a \mapsto \lambda a$, $b \mapsto b / \lambda$ leaves the loss unchanged; it is a symmetry of the energy, from which the conservation of $a^2 - b^2$ follows by Noether's theorem. The quantity

$$a^2 - b^2$$

is constant along every trajectory: differentiating it gives $2ab(s - ab) - 2ab(s - ab) = 0$. The pair $(a, b)$ moves along the hyperbola of its initial value of $a^2 - b^2$ until it approaches the hyperbola $ab = s$ of fixed points, and when the two halves start equal ($a=b$), the product $ab$ follows the sigmoid of Equations (10) to (12) that [[Learning dynamics of deep linear networks]] is about.

The same computation for a network of any depth, on a decoupled initialization, gives a conserved quantity for every pair of layers: the difference of the squared mode strengths $a_i^2-a_j^2$ ([[saxe2013exact]], Section 2). In matrix form, the layer imbalance

$$W^{(l+1)\top} W^{(l+1)} - W^{(l)} W^{(l)\top}$$

is constant in time for every $l$ ([[zhao2023symmetries]], Example 5.2 and Section 5); its vanishing is [[approximate balancedness|balancedness]].

## Formal statement

The symmetry and the conservation law are two statements of one fact. The first says what the symmetry is; the second says what the flow conserves because of it.

![[Rescaling symmetry]]

![[Conserved quantity]]

For a [[deep linear network (definition)|deep linear network]] the conserved quantity that the rescalings give is the layer imbalance, and its exact form for the three-layer network is part of the decoupling result:

![[Gradient flow on a three-layer linear network decouples into one system per singular mode]]

Approximate balancedness is preserved up to twice its tolerance along the iterations of gradient descent when it holds at initialization, which is one of the facts the convergence theorem of [[arora2019convergence]] rests on.

![[Gradient descent on a deep linear network converges at a linear rate under approximate balancedness and a deficiency margin]]

## Evidence and limits

The conservation laws are exact for gradient flow and approximate for gradient descent. [[zhao2023symmetries]] bounds the change of a conserved quantity per step of discrete gradient descent by the square of the learning rate in the two-layer linear case, and reports that the change is small in its experiments with nonlinear networks; the source says so in Section 5 and its Appendix E. The exact solutions of [[saxe2013exact]] are for whitened inputs, for the squared error, and for initializations aligned with the singular vectors of the data; trajectories from small random initial weights approximate them but are not covered by the proofs.

The general account of [[zhao2023symmetries]] is for the symmetries of the activation's equivariance and covers linear networks, homogeneous activations such as ReLU, and radial rescaling activations; for the last the symmetry algebra is antisymmetric and no conserved quantity of the general form exists, only a differential equation the flow curves satisfy (its Theorem 5.2). Its nonlinear, data-dependent symmetries leave the loss unchanged exactly for a batch of one example.

Balancedness is preserved but not created: an unbalanced initialization stays unbalanced along the flow, and the convergence theorem of [[arora2019convergence]] assumes balance at initialization rather than deriving it.

### What balance gives beyond convergence

Balance also lets the product of the layers be followed on its own. For two layers, gradient flow on the product needs the two matrices $W^{(2)}W^{(2)\top}$ and $W^{(1)\top}W^{(1)}$, and balance expresses both by the product. Balance is more than is needed. It is enough that the layer imbalance is a multiple of the identity, which also stays so along the flow.

![[Gradient flow from a relaxed balanced start closes on the product of two linear layers]]

A random initialization is not of this kind. For a hidden layer wider than the input and the output, [[A random start of two wide linear layers almost surely does not close on their product|the product almost surely has no equation of its own]] that holds for every loss, except when it is a single number. What closes from every start is a larger matrix, the [[Gradient flow on two linear layers closes on the neuron covariance at every width|neuron covariance]], and the eigenvalues that gradient flow conserves for it give [[Gradient flow on two linear layers converges exponentially from every start with a positive support gap|exponential convergence without balance]]. The general question is on [[Closure of training on a small state]].

### Which layers have a conservation law at all

The rescaling symmetries above give conservation laws. The converse question is whether an architecture has laws beyond the known ones, where a law has to hold for every dataset and every start. For the feed-forward and the attention blocks of a transformer the answer is known, one block at a time ([[tran2026conservation]]). A feed-forward block with GELU or SiLU units has none, so that none of its units is balanced in any sense that training preserves for all data:

![[Feed-forward blocks with GELU or SiLU units have no conservation law]]

An attention layer has the laws of two-layer linear networks, because the query and key projections enter it only through their product, and so do the value and output projections.

![[Every conservation law of multi-head attention comes from two Gram differences per head]]

These results are about gradient flow on a single block. Under a finite learning rate the quantities drift. For runs with full-batch gradient descent and with SGD, the source reports a drift that grows like the number of steps times the square of the learning rate, as an earlier upper bound predicts ([[tran2026conservation]], Section 6).

## Relation to other ideas

The page on [[Learning dynamics of deep linear networks]] is the exact solution this page's conservation law serves: the constant $a^2-b^2$ reduces the two-dimensional dynamics of each mode to motion along a hyperbola, and with the further assumption that the two halves are equal ($a=b$), the product $ab$ obeys the logistic equation of Eq. (10), whose solution is the sigmoid of Eq. (12), of [[saxe2013exact]]. The [[approximate balancedness]] condition is the layer-wise version of the conserved layer imbalance at zero, and the convergence theorem that uses it is on [[Gradient descent on a deep linear network converges at a linear rate under approximate balancedness and a deficiency margin]].

The deeper reason a symmetry gives a conserved quantity is Noether's theorem, which the source relates to its conservation law in its Appendix B; the wiki's account of symmetries of the loss landscape in general is planned under [[Symmetries of the loss landscape]]. The same conserved quantities decide which part of the flat minima a network explores: common initializations keep them in a small range, as [[zhao2023symmetries]] shows, which is one way the initialization shapes what training selects, the subject of [[Implicit bias of gradient descent]].

For a homogeneous network of any kind, not only a linear one, the same story runs with the positive rescalings of the activation in place of the general linear group, and the conserved quantity is the diagonal of the difference of the two Gram matrices up to the degree of homogeneity; the maximum-margin results for homogeneous networks are on [[Gradient flow on homogeneous networks converges to a KKT point of the maximum-margin problem]].