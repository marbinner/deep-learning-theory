---
type: model
aliases: [Linear network, Deep linear neural network]
summary: "A product of weight matrices: linear in its input, non-linear in its parameters."
home: "[[Model systems]]"
prerequisites: ["[[Linear regression]]"]
frameworks: ["[[Random matrix theory]]"]
explains: []
review: draft
---

> [!claim]
> A deep linear network computes a linear map but is trained on a non-convex objective, so depth changes the dynamics without changing the class of functions. For the right inputs and initialization, its gradient flow and gradient descent can be written down exactly, which is why the model carries some of the few exact statements about how deep networks train and generalize.

**Deep linear network** names a fully connected network whose every layer is linear. The composite map is a product of matrices, so the network can represent no function that a single weight matrix cannot. What the factorization changes is the training problem: the squared-error loss is a polynomial of degree $2L$ in the entries of the weights rather than a convex quadratic, and gradient descent on it behaves in ways that the same loss on a directly parameterized matrix does not. That gap between what the model computes and what training does is its subject [[learning dynamics of deep linear networks]].

Three sources carry most of the results below [[saxe2013exact]] [[arora2019convergence]] [[lampinen2019analytic]]. The first solves the gradient flow of a three-layer network in closed form, extends it to any depth, and connects the solution to initialization schemes and to nonlinear simulations; the second proves that gradient descent converges at a linear rate from initializations that need not be aligned with the data; the third adds a low-rank noisy teacher and computes the test error as a function of training time. Together they give the model its two exact accounts: one of the path training takes, one of the generalization error it reaches.

## Definition

![[Deep linear network (definition)]]

Two facts about the loss shape everything below. With [[whitened inputs]] the squared error is, up to a constant, the squared distance of the composite map from the [[input-output correlation matrix]] $C$, so the training set enters through $C$ alone. And the loss factors through the product $W^{(L)} \cdots W^{(1)}$: the network's loss equals the loss of the end-to-end linear model on the product $W^{(L)} \cdots W^{(1)}$, while the factorized parameters carry symmetries the end-to-end problem does not see. The scaling symmetry of a product of two vectors gives the three-layer dynamics a conserved quantity and an invariant submanifold of independently evolving modes [[saxe2013exact]], and the same symmetries at every depth give the deeper dynamics its conserved quantities [[saxe2013exact]].

## Why theory uses it

- **Depth without expressivity.** A nonlinear network with depth $L$ has two things to explain at once: why the extra layers help the optimization, and what the extra layers compute. In a deep linear network the second is trivial, so whatever the dynamics does with depth is attributable to the parametrization. The sources make the same argument for their own models: linear networks are "trivial from a representational perspective, but not so in terms of optimization" [[arora2019convergence]], and a full theory of deep nonlinear learning "currently remains open", whose "essential pre-requisite" is "completely understanding the linear case" [[saxe2013exact]].
- **The dynamics is solvable.** For whitened inputs and an initialization aligned with the singular vectors of $C$, the gradient flow decouples into one scalar equation per singular mode, which integrates to a closed form at every depth [[saxe2013exact]]. The training error and the test error then follow as explicit functions of training time, network size and task structure, in the limit of large input and output dimensions [[lampinen2019analytic]]. The two accounts together cover the path training takes and the generalization error it reaches, which few trained models admit.
- **It sits at the boundary of the solvable.** The loss is non-convex and the strict saddle property fails at depth three and beyond, so the model is not settled by the landscape method [[arora2019convergence]]. Its convergence guarantee instead follows the trajectory of gradient descent, a method that the landscape approach cannot reach, and for an undercomplete network the fixed points have been classified exactly: every stable fixed point is a global minimum and every other critical point is a saddle [[saxe2013exact]]. The model is therefore small enough to solve and hard enough that its solutions are about training, not about linear algebra.
- **Its conclusions transfer.** The exact solutions inspired initialization schemes for nonlinear networks and dynamical-isometry arguments that carry to nonlinear networks [[saxe2013exact]] [[lampinen2019analytic]]. Simulations of a nonlinear network with saturating activations on the same task reproduce the qualitative learning curves, plateaus and transitions of the linear theory, though not in every detail [[saxe2013exact]] [[lampinen2019analytic]].

## What it reproduces

The dynamics is the motion of the singular modes of $C$. With whitened inputs and the squared error, the loss is the squared distance of the composite map from $C$, and under a decoupled initialization the gradient flow splits into one independent system per mode, each driven by the strength $s_\alpha$ of its mode in the training data.

![[Gradient flow on a three-layer linear network decouples into one system per singular mode]]

Each mode's strength follows a sigmoid, and the time it takes is set by its own singular value: a mode with twice the singular value is learned in about half the time, up to a logarithm. The modes are therefore learned one after another, strongest first, and the training error falls in stages as each makes its transition.

![[The learning time of a singular mode is inversely proportional to its singular value]]

![[Singular modes of a deep linear network are learned in order of decreasing singular value]]

Depth changes how a mode accelerates as it grows, not the value it approaches: the scalar equation of the symmetric submanifold has the same fixed point $s_\alpha$ at every depth. On that submanifold the strength obeys a scalar equation whose exponent is set by the depth, and at a fixed learning rate the number of iterations to learn a mode falls with depth.

![[The strength of a singular mode in a deep linear network obeys a scalar equation that depends on depth]]

A discrete iteration must stay stable, and the largest stable learning rate falls roughly as the inverse of the depth. With a rate scaled that way the excess learning time of an infinitely deep network over a three-layer one is finite.

![[Learning time in a deep linear network stays finite as depth grows]]

The guarantee needs the stability to persist, and the source gives it for initializations that are approximately balanced and start close to the target. Gradient descent then reaches the global minimum at a linear rate, whatever the order in which the modes are learned on the way.

![[Gradient descent on a deep linear network converges at a linear rate under approximate balancedness and a deficiency margin]]

With two layers, training can be followed from every start, aligned or not. The state to follow is the matrix of the sums over hidden units of the products of their weights, which has the composite map as one of its blocks.

![[Gradient flow on two linear layers closes on the neuron covariance at every width]]

[[Gradient descent on two linear layers closes on the neuron covariance at every step size|Gradient descent]] closes on the same matrix at every step size. This gives a second convergence guarantee, for two layers only, that needs neither balance nor whitened inputs. The loss as a function of the composite map has to be smooth with a Polyak–Łojasiewicz inequality, and a gap in the spectrum that the flow conserves has to be positive at the start. Then [[Gradient flow on two linear layers converges exponentially from every start with a positive support gap|gradient flow converges exponentially for all time]], and [[Gradient descent on two linear layers converges at a linear rate from every start with a positive support gap|gradient descent converges at a linear rate]] below an explicit step size. With a hidden layer wider than the input and the output, the composite map on its own has no equation that serves every loss, [[Which starts of two wide linear layers close on their product|except from special starts]]. The general question is on [[Closure of training on a small state]].

The fixed points decide which map a narrow network ends at. With a hidden layer narrower than the input and the output, the only stable fixed point is the truncation of $C$ to its $m$ strongest modes: the network keeps the strongest input-output associations and discards the rest, with no penalty term telling it to.

![[A three-layer deep linear network learns the best rank-m approximation of its input-output correlation matrix]]

Which of these behaviours a real initialization shows depends on how far it is from the decoupled submanifold. On MNIST, a random orthogonal initialization gives learning times that do not grow with depth, while a scaled Gaussian one, which preserves the norm of back-propagated gradients but not the singular values of their product, does grow.

![[A random orthogonal initialization gives learning times that do not grow with depth]]

Generalization follows the same mode dynamics, read against a low-rank teacher. A teacher's singular modes appear in the noisy training data as outlier singular values above the Marchenko-Pastur sea of the noise; a student learns them in that order, so the test error falls while the signal modes are learned and rises once the wave of learning reaches the noise modes, and its minimum sits at an intermediate training time. The source also gives a non-gradient construction that sets each mode's strength to its optimal value and provably reaches a lower test error than gradient descent's stopping point [[lampinen2019analytic]].

![[Test error in a deep linear network falls and then rises as the modes of the data are learned]]

The exact solutions also give one qualitative statement about nonlinear networks, on the task the source tried: a network with saturating activations trained on a hierarchical task reproduces the sigmoids, the plateaus and the sharp transitions of the linear theory, while starting to overfit earlier than its linear counterpart [[saxe2013exact]] [[lampinen2019analytic]].

## What it leaves out

- **The function class is trivial.** The composite map is a single matrix, so the model says nothing about how a nonlinear network represents a function, and nothing about feature learning. The source reports that a nonlinear network reproduces the qualitative learning curves on the task it tried, and that it overfits earlier than the linear one [[saxe2013exact]] [[lampinen2019analytic]]; the model itself contains no mechanism that could explain why.
- **The exact solutions need aligned initializations.** The decoupled initialization gives each mode its singular vectors at $t = 0$ and removes the competition between modes; small random initializations only approximate the trajectories from it [[saxe2013exact]]. The order of learning is proved for a student that already has the singular vectors of the data, and a random student follows it with a lag, longer for deeper students [[lampinen2019analytic]].
- **The whitening is part of the setting.** Every exact result above takes the inputs whitened, so that $C$ carries the whole training set; on unwhitened data the dynamics couples the modes and the closed forms no longer hold, and the source's own MNIST experiments use a correlation matrix that is not whitened [[saxe2013exact]]. The convergence guarantee also takes whitened data, which is what makes the loss the distance to the target [[arora2019convergence]].
- **The loss and the algorithm are fixed.** Squared error, full-batch gradient flow or gradient descent, no momentum, no weight decay, no stochasticity, no early stopping built into the objective. The early-stopping result of the generalization theory is about a stopping rule the learner applies from outside; the sources do not treat stochastic gradients, and the convergence guarantee treats a learning rate that depends on the depth and the target. For two layers, [[zhang2026global]] covers every smooth loss of the composite map with a Polyak–Łojasiewicz inequality, and heavy-ball momentum in continuous time under a condition on the initial energy and the damping (its Theorem 5.2).
- **The generalization theory is asymptotic and idealized.** The test-error formula is a limit in which the input and output dimensions grow together at fixed aspect ratio with the teacher rank held fixed, and it assumes a training-aligned student; its match with a random student is numerical, not proved [[lampinen2019analytic]]. The noise model is isotropic Gaussian at unit variance, a choice of scale [[lampinen2019analytic]].
- **The convergence guarantee says little about the path.** It bounds when the loss reaches zero, not which global minimum is reached, not the order in which modes are learned, and not the rate in a form uniform over depths: the allowed learning rate falls with the depth and with the size of the target [[arora2019convergence]]. Both of its conditions are necessary in the sense that violating either can make gradient descent fail to converge at any learning rate, and the source gives such examples [[arora2019convergence]].

## See also

- [[Learning dynamics of deep linear networks]] for the dynamics in detail, with the intuition behind the mode equations.
- [[Linear regression]] for the directly parameterized problem that this model lifts, and [[Matrix factorization]] for the two-layer factorization that carries the implicit bias of gradient descent into the same setting.
- [[Random features model]] for the other exactly solvable network, in which the features are fixed instead of learned.
