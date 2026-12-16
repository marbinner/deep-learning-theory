---
type: open-problem
summary: "For which nonlinear regression tasks do gradient descent with and without momentum select different interpolants at matched effective step size?"
home: "[[Open problems]]"
prerequisites: ["[[Implicit bias of gradient descent]]", "[[Momentum]]"]
status: open
review: draft
---

> [!open]
> For which nonlinear regression tasks do gradient descent with and without momentum select different interpolants at matched effective step size?

## The question

Consider a regression task with more parameters than samples and at least one interpolant, so that the training loss has several global minima and the optimizer must select one of them. Compare [[Gradient descent (definition)|gradient descent]] with gradient descent with [[Heavy ball momentum|momentum]], or their continuous-time limits [[Gradient flow (definition)|gradient flow]] and [[Momentum gradient flow|momentum gradient flow]], from the same initialization, with the step size and momentum parameter calibrated so that the two runs have the same *effective* step size. For which choices of the task — the data, the loss, the nonlinear parameterization and the initialization — do the two runs reach different limiting interpolants?

The phrase *matched effective step size* is not used identically across the sources. For the continuous-time momentum flow the [[Momentum gradient flow|momentum flow parameter]] is $\tau = \eta/(1-\beta)^2$, where $\eta$ is the step size and $\beta$ the momentum parameter of the heavy ball update ([[papazov2024leveraging]], Proposition 1). A related calibration matches the effective learning rate $\eta/(1-\beta)$ of heavy ball with the step size of gradient descent, and studies the finite-step-size implicit regularizer at that calibration. The theory of the heavy ball flow [[lyu2025heavy]] instead keeps the step size and momentum parameter fixed and compares the discrete iterates with a modified first-order flow. No source states the question above as a single conjecture, and a complete answer would have to fix which of these calibrations is meant and which part of the setup is allowed to vary.

In regression the limit is a finite interpolant, so the question is about the point selected in the affine or nonlinear set of interpolants. In separable classification the parameter norm diverges and only its direction can be compared; the results there are stated in the paragraph on classification below. The question is the momentum counterpart of [[Step size and solution selection]] and one facet of [[Optimizer-dependent implicit bias]].

## What is known

For linear least squares, momentum does not change the selected interpolant once the initial speed is zero. The continuous momentum flow with parameter $\tau$ converges to the projection of an effective initialization $w_0 + \tau \dot{w}_0$ onto the interpolation set:

![[Momentum gradient flow on linear least squares converges to a projection of an effective initialization]]

With $\dot{w}_0 = 0$ the effective initialization is $w_0$, so every $\tau$ selects the same minimum-norm-type interpolator as gradient flow. A non-zero initial speed, or a second initial iterate unequal to the first in a discrete run, can shift the effective initialization and hence the limit, but that is a difference in the initialization rather than in the optimizer's selection rule. On this linear least-squares problem, with the standard zero initial speed, momentum does not furnish an example of two different interpolants.

The nonlinear parameterization that has been analyzed is the two-layer [[Diagonal linear network|diagonal linear network]] trained on the [[Squared loss]]. Under gradient flow its bias is the hyperbolic entropy at the initial balancedness $\Delta_0$. Under momentum gradient flow the hyperbolic-entropy scale is instead the asymptotic balancedness $\Delta_\infty$, which evolves along the trajectory:

![[Momentum gradient flow on a diagonal linear network selects the hyperbolic-entropy projection at its asymptotic balancedness]]

The source stresses that $\Delta_\infty$ depends on the whole trajectory in an intricate way, and therefore that it cannot in general compare the interpolator selected by momentum gradient flow with the one selected by gradient flow ([[papazov2024leveraging]], Section 3.2). What it does prove is a comparison in the regime where the balancedness stays positive throughout training:

![[Small momentum flow parameters reduce the balancedness of a diagonal linear network and select a sparser interpolant than gradient flow]]

In that regime the asymptotic scale is coordinatewise smaller than the initial one, and the source says this gives the momentum interpolator better sparsity guarantees than the gradient flow interpolator. The comparison is between the scales of the two regularizers, not a theorem that the two limiting vectors differ on a fixed data set; the source also notes that its sufficient bound on the flow parameter for the balancedness to stay positive is loose, and that the empirically optimal parameter lies where the balancedness hits zero, outside the corollary.

For the discrete heavy ball update, the heavy ball flow of [[lyu2025heavy]] carries the counterterms that match the discrete iterates to a chosen order of the step size. On the same diagonal linear network it gives a modified hyperbolic-entropy potential, with an effective scale $\kappa_j(t)$ rescaled along the trajectory and a symmetry-breaking linear term:

![[Heavy ball flow on a diagonal linear network selects the minimum of a modified hyperbolic entropy at a rescaled initialization]]

The source states that the complete characterization of the counterterms for diagonal linear networks is open, and that its leading second-order computation makes the potential closer to the $\ell_1$ norm and hence yields a sparser limit when the gradient-squared integral dominates ([[lyu2025heavy]], Corollary 3.2). Its statement is for the continuous approximation and assumes the limit is an interpolating solution.

For stochastic momentum gradient descent on the diagonal linear network, the same asymptotic-balancedness characterization holds in discrete time, with trajectory sums in place of the continuous-time integrals:

![[Stochastic momentum gradient descent on a diagonal linear network selects the hyperbolic-entropy projection at its asymptotic balancedness]]

The discrete statement assumes convergence of the iterates and nonzero asymptotic balancedness. A decrease $\Delta_\infty < \Delta_0$ is proved when the reparametrized iterates do not change sign, but the source could not prove that they do not change sign for small effective parameter ([[papazov2024leveraging]], Section 4.1). The asymptotic balancedness again depends on the whole trajectory, and the source reports that it cannot extract a closed formula in terms of the step size and momentum.

The classification results mark a boundary of the question rather than an answer to it. On linearly separable data with a linear predictor and an exponential-tailed locally smooth loss, gradient descent with constant momentum converges in direction to the same $\ell_2$ maximum-margin classifier as gradient descent without momentum:

![[Gradient descent with momentum on separable linear classification converges to the maximum-margin direction]]

The same direction is the limit of normalized momentum mirror flow and normalized momentum mirror descent on separable linear classification for the mirror geometry of an absolutely homogeneous potential ([[Normalized momentum mirror flow converges to the maximum-margin direction of the mirror geometry]], [[Normalized momentum mirror descent selects the same maximum-margin direction as momentum-free descent]]). In this setting the norm diverges, so these statements compare only limiting directions and say nothing about which finite interpolant a regression problem selects.

Read together — this wiki's reading of the statements above — the known results say that momentum can alter the regularization scale of a diagonal linear network: the scale becomes the trajectory-dependent asymptotic balancedness $\Delta_\infty$ rather than $\Delta_0$, and for small flow parameters it decreases and is associated with sparser interpolants. They do not provide a theorem of the form "on this nonlinear regression task, gradient descent and matched momentum reach two different interpolants." The linear least-squares case gives the opposite verdict with zero initial speed. The gap is the nonlinear regression setting with a fixed task and a proved comparison of the two limit points.

## What a solution would have to show

A negative answer would exhibit a nonlinear regression task — data, loss, parameterization and initialization — and two choices of momentum calibration, both on which the iterates converge to a global minimum of the training loss, such that the two limiting interpolants are provably different. The proof would have to establish the difference for the two limits, for instance by giving them in closed form or bounding their distance away from zero, and it would have to keep the initialization and the effective step size fixed between the two runs. It must not be a difference produced only by a different initial velocity or effective initialization, as in the linear least-squares theorem above.

A positive answer would characterize a class of tasks on which the limit is the same for every momentum parameter at matched effective step size, or characterize exactly which trajectory-dependent quantity controls whether the limit changes. For the diagonal linear network the candidate quantity is the asymptotic balancedness $\Delta_\infty$; a theorem of the positive form would say when $\Delta_\infty = \Delta_0$ and when the resulting hyperbolic-entropy projection coincides with the gradient-flow projection. The existing statements leave both directions open: the comparison $\Delta_\infty < \Delta_0$ holds under a sign condition that is not proved for all small parameters in discrete time, and the general dependence of $\Delta_\infty$ on the step size, momentum and data is not characterized.

What the results above leave out of both forms, on this wiki's reading: none constructs two matched finite-interpolant limits for a fixed nonlinear regression problem; none characterizes the full stability region of step size and momentum on which the iterates converge to an interpolant; the diagonal-network statements assume boundedness or convergence of the iterates and nonzero asymptotic balancedness; the discrete sparse comparison needs the unproved sign condition; and none measures the generalization error of the different limits. The classification theorems do not address finite interpolants because the parameter norm diverges there.

## Approaches tried

The continuous-time momentum-flow approach. [[papazov2024leveraging]] replaces discrete momentum with the second-order flow whose single parameter is $\tau = \eta/(1-\beta)^2$, then tracks the predictor through a time-varying mirror flow with potentials built from the hyperbolic entropy. It solves the linear least-squares case exactly, gives an implicit-regularization characterization for the diagonal linear network at the asymptotic balancedness, and proves the small-$\tau$ sparsity comparison. It stops at the trajectory dependence of $\Delta_\infty$, which prevents a general comparison of the momentum and gradient-flow interpolants, and at the boundedness assumption on the non-convex second-order flow.

The backward-error / heavy-ball-flow approach. [[lyu2025heavy]] keeps the discrete heavy ball recursion and constructs a first-order piecewise-continuous flow with counterterms whose discretization error can be controlled to arbitrary order of the step size. Applied to the diagonal linear network it yields a modified hyperbolic-entropy potential with a rescaled effective initialization and a symmetry-breaking term. It stops at the continuous approximation and the open characterization of the counterterms, and it assumes an interpolating limit. Its numerical experiment on a two-parameter model `f(x; a_1, a_2) = a_1 a_2 x` is consistent with momentum and gradient descent selecting different points of the interpolation set, but the paper reports it as an experiment, not as a theorem.

The classification margin approach. On separable data the parameter norm diverges, and the question becomes whether momentum changes the limiting maximum-margin direction. For constant-momentum heavy ball on linear classification [[wang2022does]] proves it does not; for normalized momentum mirror flow and descent the same direction is proved for the mirror geometry. These results identify the regime where the direction is rigid; they do not settle the finite-interpolant question for nonlinear regression.

The missing direct-computation approach. What no source above does is take a fixed nonlinear regression task, compute or bound the two limiting interpolants at matched effective step size, and show that momentum changes which global minimum is reached. The diagonal-network theory identifies the quantity that would control such an example — the asymptotic balancedness — but leaves its general comparison with the initial balancedness open.
