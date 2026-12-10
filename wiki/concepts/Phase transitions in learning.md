---
type: concept
summary: "Sharp changes in generalization as the amount of data or the size of the model crosses a threshold."
home: "[[Scale and emergence]]"
prerequisites: []
frameworks: ["[[Statistical mechanics of learning]]", "[[Replica method]]"]
models: ["[[Perceptron]]", "[[Teacher-student setup]]", "[[Committee machine]]"]
explains: ["[[Grokking]]", "[[Abrupt transitions in training]]"]
status: partial
review: draft
---

> [!claim]
> In several learning problems the generalization error is not a smooth function of the amount of data or of the size of the model: past a critical value of a control — the number of patterns per parameter, the sample complexity of a teacher-student problem, the strength of the coupling in a trained network — an order parameter jumps or changes its power law, and the wiki records such a threshold in the storage problem, in a committee machine, in a perceptron trained by gradient flow and in one hidden layer at equilibrium.

**Phase transitions in learning** are the sharp changes of the state of a trained model as one size of the problem crosses a threshold. The idea matters because it gives a name to a set of observations that otherwise look unrelated: a network that can no longer fit its training set at a critical number of patterns per parameter, a student whose hidden units stop being interchangeable at a critical sample complexity, a test error that falls to zero with a critical exponent long after the training error has, a loss curve that jumps where a metric becomes discontinuous. The page reads them with one vocabulary, which no single source groups under it: a quantity that is smooth away from the threshold — an entropy, an overlap, a test error — behaves non-analytically at it, with a **control** that is tuned, an **order parameter** that reports the phase, a **critical value** of the control, and an **exponent** that says how the order parameter approaches the critical value.

What the wiki has is a set of solved or computed models, not one theory. Each page below states a transition in one problem, with the control that produces it and the quantity that changes; this page collects them, says what they share, and marks where the sharpness is in the model rather than in the data. The framework that produces most of them is [[Statistical mechanics of learning]]; the calculation behind the capacity transitions is the [[Replica method]], and the grokking models are solved by saddle-point analysis of an action.

## Intuition

Take a model with many parameters and a random training set, and count how many parameter vectors fit it. With no constraints every parameter is a solution; each pattern removes a part of parameter space, and the fraction that is left — the volume of consistent weights — falls as the number of patterns grows. In the limit of a large input dimension with the number of patterns per dimension fixed, that fraction is exponential in the input dimension, its exponent is a single number, and that number falls to zero at a critical load: below it a typical draw of the patterns leaves an exponential number of weight vectors that classify every pattern with the required margin, above it the set is empty and no weight vector fits ([[Critical storage capacity]]; [[malatesta2023high]], Section 2.6). The same computation gives the geometry on the way down: the typical distance between two solutions shrinks to zero as the critical load is approached, so the solution space collapses to a point at the transition rather than breaking into pieces first, for the spherical perceptron with a non-negative margin, where the set of solutions is convex.

The second family of transitions is a symmetry breaking. A student with several hidden units trained on labels from a teacher with several has an exchangeable set of units, and the point at which every student unit has the same overlap with every teacher unit is a stationary point of the equations of motion that is not a minimum. Below a critical sample complexity the learner keeps that symmetry and each of its units estimates the same function; above it the symmetry breaks, each unit commits to one teacher unit, and the error drops. The order parameter is the difference between the diagonal and the off-diagonal entries of the overlap matrix of the student's units, and the transition is where that difference appears ([[Committee machine specialization transition]]; [[Online learning dynamics in teacher-student models]]).

The third family is about time. A model can fit its training set and still not generalize, and then generalize in a jump. In the solvable perceptron models that show this, the test error falls to zero as a power of the time to the transition, with an exponent that depends on the data, and the transition is second order ([[Grokking in a solvable perceptron model is a phase transition]]). In the same source's tensor-network model of a local rule, the transition can instead be first order: with the exact attention tensors the test error jumps by $1/4$ at the transition ([[zunkovic2022grokking]], Section 4.3.1). A network at equilibrium shows the same thing from the other side: in a joint limit of the data size, the width and the noise, the posterior over the weights of one hidden layer becomes exactly a mixture of Gaussians centred on the saddles of its action, and when a saddle at a nonzero overlap with the teacher crosses in action value with the saddle at zero overlap, a finite fraction of the neurons aligns with the teacher at once — a first-order transition, and in the modular-algebra model the coefficient that measures the test-RMSE stays constant until then and falls after ([[First-order phase transition at the grokking transition]]).

What all four have in common is that the sharp change is a property of a limit: the number of patterns and the input dimension both grow, or the width, the data and the noise grow together. Away from the limit of the teacher-student model the source shows numerically that the first-order transition persists for finite data sets and finite widths, accompanied by delayed generalization ([[rubin2024grokking]], Appendix D); the transition in the other models is likewise a limit statement, and the sources do not compute what a finite model does at its threshold.

## The smallest model that shows it

The smallest is the storage problem for the spherical perceptron, and it has no teacher and no generalization error: the patterns are random and their labels are random, and the question is only how many of them one weight vector can classify with a margin.

Let the weights lie on the sphere of radius $\sqrt{d}$ in $\mathbb{R}^d$, let the $n$ patterns be independent standard Gaussian vectors, and require of every pattern that its stability, the inner product of the weight vector with the pattern divided by $\sqrt d$, be at least $\kappa \ge 0$. The Gardner volume is the measure of the weights that satisfy all $n$ constraints; its logarithm per dimension is the entropy of solutions, and the replica-symmetric calculation gives it as a function of the load $\omega = n/d$ and the margin. At zero margin the entropy vanishes at $\omega_{\mathrm{c}} = 2$, twice the input dimension, and for a general margin the critical load is the reciprocal of a function of the margin; the entropy diverges to $-\infty$ at that load, which is the transition ([[Replica-symmetric critical capacity of the spherical perceptron]]).

![[Critical storage capacity]]

Two things in this model are worth keeping. The first is that the control is a ratio of sizes, not a quantity of the data: the transition is at a number of patterns per dimension, so it says nothing about which patterns. The second is that the transition is a change in what exists — below it consistent weights exist in exponential number, above it none do — and not in the quality of a fit. The same source shows that the geometry changes with it: the typical distance between two solutions goes to zero at the critical load, and for a negative margin, where the solution set is no longer convex, the replica-symmetric value is only an upper bound.

## Formal statement

The transitions the wiki states, one per problem, with the control that produces each and the order parameter that changes.

**A capacity, as a fraction of the input dimension.** The load at which the volume of consistent weights vanishes, for the spherical perceptron and a margin:

![[Replica-symmetric critical capacity of the spherical perceptron]]

**A symmetry breaking in a teacher-student problem.** The specialization of the hidden units of a committee machine at a critical sample complexity, continuous for Gaussian and binary weights and discontinuous towards perfect generalization for binary ones, and the gap between what an algorithm reaches and what is information-theoretically possible:

![[Committee machine specialization transition]]

**A capacity of a two-layer network.** The critical learning capacity of a tree-like committee machine, which the source computes by a replica analysis of the volumes of its internal representations:

![[Committee machine capacity]]

**A test error that falls with a critical exponent.** The solvable perceptron model of [[Grokking]], in which the test error reaches zero at a finite time with an exponent set by the data distribution at the boundary of its support:

![[Grokking in a solvable perceptron model is a phase transition]]

**A first-order transition of a trained network at equilibrium.** The one-hidden-layer network of [[rubin2024grokking]], whose posterior becomes a mixture of Gaussians and, in the modular-algebra model, whose coefficient that measures the test error stays constant and then falls:

![[First-order phase transition at the grokking transition]]

**A peak at the interpolation threshold.** The risk of minimum-norm least squares on isotropic features, which is pure variance below the interpolation threshold, diverges at it, and beyond it is a falling variance plus a rising bias — the transition of [[Double descent]] as a singularity of a formula rather than as a change of phase:

![[Asymptotic risk of minimum-norm least squares with isotropic features]]

**A threshold that is observed, not computed.** The jamming transition of a fully connected network, where the fraction of unsatisfied training examples jumps as the number of examples per parameter crosses a narrow interval:

![[The fraction of unsatisfied constraints jumps at the transition]]

## Evidence and limits

The wiki has no figure that plots any of these quantities against their control, so the page shows none.

The evidence differs by kind, and the differences matter more than the common vocabulary.

- **The capacities are heuristic.** The replica computation of the critical load is not a proof: the continuation to zero replicas is assumed, and the saddle point is evaluated under an ansatz rather than derived ([[Replica-symmetric critical capacity of the spherical perceptron]], Derivation). The zero-margin value $\omega_{\mathrm{c}} = 2$ was proved rigorously by Cover in 1965, as the source says; the replica calculation is not that proof. For the committee machine the free-entropy formula was proved under a technical assumption, but the location of the specialization transition is read off the state-evolution curves of a figure, and the theorem does not cover it ([[Committee machine specialization transition]], Derivation). The tree-like committee machine's capacity is the source's expectation that its critical capacity equals the two entropies it computes, not a derived equality ([[Committee machine capacity]], Remarks).
- **The grokking transitions are solvable models, not measurements.** The perceptron model is a linear predictor with explicit penalties on synthetic separable data, trained by gradient flow, and its exponent is computed in the limit of infinite training time; the teacher-student model is one hidden layer with an error-function activation, trained to equilibrium by Langevin dynamics, analysed in an equivalent-kernel limit in which the number of data points is taken to infinity — a limit that the source says washes out the generalization gap of [[Grokking]] and keeps the feature-learning mechanism ([[First-order phase transition at the grokking transition]], Remarks). Neither is a trained network on a task.
- **The interpolation threshold is proved, and it is a different kind of statement.** The risk of minimum-norm least squares has an exact limit in the proportional regime, and it diverges as the ratio of features to samples crosses one. The singularity is in the formula for the risk of an estimator; this page reads it as not a change of phase of a system — the sources do not describe an order parameter or a symmetry here — and with a positive ridge penalty the same model has no non-analyticity at all ([[Kernel regression with a white band-limited spectrum has a double descent peak with noise]], Remarks).
- **The observed transitions are read off data.** The jump of the fraction of unsatisfied constraints at the jamming transition is reported for fully connected networks trained to global minima on random data, over a narrow interval of examples per parameter and at asymptotically long learning times; the source does not prove the discontinuity. Its companion states that the location of the transition does not depend on the depth or on the input dimension for random data, and that on MNIST it sits at a smaller number of parameters.
- **What the transitions do not say.** None of them gives the time at which a real network's transition happens, and none of them is a statement about a network trained on a real dataset. The critical exponents of the solvable models are exponents of a flow or of an equilibrium, not of a training run; [[Abrupt transitions in training]] and [[Grokking]] record what is known and unknown about the runs themselves.

## Relation to other ideas

- **[[Statistical mechanics of learning]]** is the framework: the order parameters, the teacher-student setting, the typical case and the phase diagram are its objects, and this page is the set of transitions that fall out of it.
- **[[Replica method]]** is the calculation behind most of them, and [[Replica overlap]] the order parameter it computes; the method's output is typically a critical value together with the behaviour of an order parameter on each side.
- **[[Critical storage capacity]]** is the quantity the first transition defines; [[Jamming transition in neural networks]] is the same question for a deep network with a hinge loss, read as a packing transition, and [[Memorization of random labels]] is what a network does above its capacity.
- **[[Committee machine]]** is the model system of the symmetry breaking, and [[Online learning dynamics in teacher-student models]] gives the dynamical version of it: a plateau around a saddle of the order-parameter equations, then specialization.
- **[[Grokking]]**, [[Abrupt transitions in training]] and [[Emergent capabilities]] are the phenomena that the last two transitions are offered as accounts of; the first two are about training runs, and [[Emergent capabilities]] is contested — [[schaeffer2023emergent]] argue that the sharpness of some scaling curves is in the metric and not in the models, which is a warning that a sharp curve is not by itself a phase transition.
- **[[Double descent]]** and [[Benign overfitting]] are the transitions of estimation theory: a peak at the interpolation threshold rather than a change of phase, and the question of what an interpolating fit costs.
- **[[Neural scaling laws]]** and [[Theory of neural scaling laws]] are the smooth side of the same question: how the loss falls with the size of the data and of the model, with no threshold in it. Where a scaling law is a power law over orders of magnitude and a transition is a change of the power, the two are descriptions of different ranges of the same curve.
- **[[Edge of chaos]]** and [[Edge of stability]] are thresholds of a different kind: the first is a boundary in the plane of the weight variances at initialization, where the depth over which correlations survive diverges; the second is a boundary in the sharpness of a trained point, where a step of gradient descent stops being stable. Both are called critical, and neither is a change in what the model can generalize.
- **[[Open problems]]** collects what is unknown: [[Origin of abrupt capability transitions]] asks when and why a capability appears suddenly, which is the question this page's models answer only inside their limits.