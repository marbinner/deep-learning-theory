---
type: model
summary: "Models of training in which the loss or the network's output is quadratic in the parameters, the settings in which gradient descent separates into eigenmodes and the catapult and edge of stability are proved."
home: "[[Model systems]]"
prerequisites: ["[[Gradient descent (definition)]]", "[[Sharpness]]"]
frameworks: []
models: []
explains: ["[[Edge of stability]]", "[[Progressive sharpening]]"]
review: draft
---

> [!claim]
> A quadratic model of training replaces a network's loss, or its output, by the second-order term of its expansion in the parameters; the first makes the dynamics of gradient descent exactly solvable mode by mode, and the second is the next-simplest class after the linearized network, the one in which the curvature moves, in which the edge of stability is proved for quadratic objectives in two dimensions, and which with a symmetric spectrum is the catapult.

**Quadratic models of training** are the models in which the object that is trained is a quadratic function of the parameters. There are two of them, and they answer different questions. In the first, the training objective is replaced by its second-order Taylor expansion at a point of parameter space: the Hessian is then a fixed matrix, and gradient descent is a linear map whose behaviour along each Hessian eigenvector is a one-dimensional quadratic. In the second, the network's output is replaced by its second-order expansion in the parameters: the loss is then quartic, the Hessian moves as the parameters move, and the model can show the curvature dynamics that the first cannot. The first is the model used to study stability, learning-rate scheduling, batch-size scaling and preconditioning ([[meterez2026defense]], Section 1); the second is the next-simplest class of predictive models after the linearized one, and the class in which, for quadratic objectives in two dimensions, [[progressive sharpening]] and the [[Edge of stability|edge of stability]] are proved — and, with a symmetric spectrum, the [[Catapult mechanism|catapult]] ([[agarwala2022second]], abstract and Section 2.2.1).

The two sit one rung above the linear model in the ladder of expansions. A linear model of the output is the [[Neural tangent kernel|linearized network]], in which the features are fixed and the loss is a quadratic function of the parameters ([[agarwala2022second]], Section 3.1). Expanding the output one order further gives the second-order regression model; expanding the loss to second order around a point of the trajectory gives the local quadratic model. Both are tractable for the same reason: a quadratic function is determined by a matrix, and the matrix can be diagonalized.

## Definition

The first model replaces the objective.

![[Quadratic model of training (definition)]]

The second replaces the output.

![[Second-order regression model (definition)]]

The difference is what makes each useful. In the first model the Hessian is the same at every point ([[cohen2021gradient]], Section 2), so the curvature of the objective is fixed; the model can say whether a step is stable, but it cannot describe a curvature that changes during training. In the second the Hessian depends on the parameters, because the loss is the square of a quadratic function; the curvature can rise and fall, and this is the class in which, for quadratic objectives in two dimensions, progressive sharpening and the edge of stability are proved ([[agarwala2022second]], abstract).

## One dimension at a time

Take the first model in one dimension: the objective is $\mathcal{L}(\theta)=\frac{1}{2}a\theta^2$ with $a>0$, and gradient descent with step size $\eta$ sends $\theta_t$ to $\theta_{t+1}=(1-\eta a)\theta_t$. The factor $1-\eta a$ is the whole dynamics. If $0<\eta a<2$ the factor lies between $-1$ and $1$, the iterates converge, and for $\eta a>1$ they approach the minimum from alternating sides. If $\eta a>2$ the factor is below $-1$, the iterates oscillate with growing magnitude, and they diverge. The value $a=2/\eta$ is the stability threshold, and the same calculation in the eigenbasis of a quadratic objective gives the general result ([[cohen2021gradient]], Section 2).

![[Gradient descent on a quadratic model is decoupled along the eigenvectors of the Hessian]]

The result says that a quadratic objective is not merely solvable: it is a collection of independent one-dimensional problems, one per Hessian eigenvector, each with its own curvature. The coordinates whose eigenvalues lie between zero and $2/\eta$ converge, and those above $2/\eta$ or below zero diverge. This is why the model is used to reason about step sizes and preconditioning: the spectrum matters, and each mode can be treated on its own ([[meterez2026defense]], Section 1).

The divergence half is stated on its own, because it is the half that the edge of stability uses.

![[Gradient descent diverges on a quadratic above the stability threshold]]

## Formal statement

The second model is the one in which the curvature moves. Its loss is quartic in the parameters, and in the one-output, two-parameter form the dynamics close in the residual and the curvature ([[agarwala2022second]], Section 2.2).

![[The symmetric second-order regression model follows the catapult and shows no edge of stability]]

The statement says that, after the paper's rescaling to eigenvalues $-1$ and $1$, the rescaled curvature $T_t(0)=\eta\lambda_{\max}$ is driven away from $4$: below that value it falls, above it it rises. The edge of stability is at $T=2$, that is $\lambda_{\max}=2/\eta$, so a trajectory whose curvature decreases through it keeps decreasing instead of settling there. This is the quadratic model of the catapult: the source shows that it is equivalent to a one-hidden-layer linear network with one training point, the model in which [[lewkowycz2020large]] analysed the catapult, and the curvature falls through the threshold rather than hovering at it ([[agarwala2022second]], Section 2.2.1).

The asymmetric spectrum is the one that produces the edge of stability ([[agarwala2022second]], Section 2.2.2).

![[The asymmetric second-order regression model sharpens to the edge of stability]]

The theorem proves, in the minimal model, the sharpening and the settling near $2/\eta$ that [[cohen2021gradient]] reports for full-batch gradient descent on networks, with the limiting value a gap of order $\varepsilon$ below $2/\eta$. The mechanism is visible in the two-step dynamics. The residual changes slowly near a curve in the plane of residual and curvature, the distance from that curve contracts at a rate proportional to the square of the residual, and the residual itself decays at a rate proportional to $\varepsilon$; the separation of timescales leaves the distance at a small negative value, which is the gap below $2/\eta$ ([[agarwala2022second]], Section 2.2.2 and Appendix B.4).

## Why theory uses it

A quadratic model is the simplest optimization problem with a nontrivial spectrum ([[meterez2026defense]], Section 1). The objective is determined by a symmetric matrix, the gradient is affine, and gradient descent is a product of the same linear map at every step. The loss at a step, the stability of a step size and the effect of a preconditioner are then functions of the eigenvalues, and can be computed for a given spectrum rather than bounded over a class of problems.

The second reason is local. A network's objective is not quadratic, but its second-order expansion at a point is. [[meterez2026defense]] test how far that expansion reaches in a 150M-parameter transformer: continuing training on the local quadratic expansion at a checkpoint follows the true validation loss for windows of 5 to 10% of the training budget from checkpoints at 80% of training and later, and for at most a few percent from the 60% and 70% checkpoints. The linearized network matches better at early checkpoints, and the paper leaves open why the quadratic expansion only begins to match after 60% of training (Section 3.3 and Section 6).

![[A local quadratic expansion predicts the pretraining dynamics of a language model]]

The finding is evidence for the model, not a theorem about it: the expansion is refitted at every checkpoint, and the paper measures the window in which one fit remains accurate. What it shows is that the local quadratic problem is not only a toy: in the model and task it studies, the loss along the optimizer's trajectory is close to the loss of a quadratic problem for a nontrivial fraction of training ([[meterez2026defense]], Section 3.3).

## What it reproduces

**The catapult.** The symmetric second-order model is the one-sample linear network of [[lewkowycz2020large]], and the source shows that its curvature decreases whenever it is below $4/\eta$, so a trajectory that crosses $2/\eta$ keeps going instead of settling there. The statement above gives the sign of the curvature update in the rescaled variables of the model; the full catapult analysis, with the three learning-rate phases and the maximum $4/\lambda_0$, is in [[The curvature of the one-sample linear network falls during the catapult phase]].

**The edge of stability.** The asymmetric second-order model sharpens from below and settles within a gap of order $\varepsilon$ below $2/\eta$, which is the sharpening towards the threshold and the stabilization near it that [[cohen2021gradient]] reports for full-batch gradient descent on networks; in the network the sharpness hovers at or just above the threshold, and in the model the limit is just below it. The model does not need a network: a quadratic output with one small negative and one positive eigenvalue is enough, which is the source's suggestion that the phenomenon may be a more general property of discrete learning in high-dimensional non-linear models and not of deep networks alone ([[agarwala2022second]], Section 5.1).

**The local expansion of a real run.** The transformer experiment above shows the expansion tracking the loss of a real pretraining run for a window, and the source also measures the Hessian spectrum and the stability boundary of that run ([[meterez2026defense]], Sections 4 and 5).

## Evidence and limits

The proved statements are about small models, and their limits are the limits of those models.

- **The edge-of-stability theorem is two-dimensional.** It is stated for two parameters, one output, a curvature matrix with eigenvalues $-\varepsilon$ and $1$, and a constant term zero. The source reports that higher-dimensional models show the same behaviour generically, with a phase diagram of the final curvature against the initialization variances (Section 3.3), but that is a numerical observation, not part of the theorem.
- **The catapult statement is a sign, not a phase diagram.** It gives the direction of the curvature update in the symmetric model; the three phases, the maximum learning rate and the width limit are in the source of the catapult itself, [[lewkowycz2020large]], and are not re-proved here.
- **A quadratic loss cannot sharpen.** The first model has a constant Hessian, so its sharpness cannot rise. [[cohen2021gradient]] reports that gradient descent on a network tracks the quadratic Taylor approximation before the sharpness reaches $2/\eta$ and that the real dynamics departs from it at the edge (Section 3.2); the approximation is a model of stability, not of the approach to the edge.
- **The second-order model drops the third derivative.** It is an expansion of the output, so the third and higher derivatives are zero. [[agarwala2022second]] reports that a quadratic expansion of a real network captures the first return of the curvature to $2/\eta$ but not the period and magnitude of the later oscillations (Section 4).
- **The empirical window is one setting.** The transformer result is for one model scale, one architecture, one dataset and one optimizer; the paper says that other scales and optimizers are left to future work (Section 6). The statement records the initialization as unreported.
- **The data enter only through the expansion.** The models are about the geometry of the objective in parameter space. The first is an abstract quadratic objective with no data in it; the second is an expansion of a network's output, and the data enter only through the value and the derivatives at the reference point.

## Relation to other ideas

- **[[Neural tangent kernel]].** The linearized network is the first-order expansion of the output, and the second-order regression model is its first correction: with the quadratic term zero the model is the linearized one, and with it nonzero the Jacobian changes during training ([[agarwala2022second]], Section 3.1).
- **[[Sharpness]].** The curvature that the second-order model tracks is the largest eigenvalue of the neural tangent kernel of the model; the source notes that for a twice-differentiable model with the squared loss it agrees with the largest Hessian eigenvalue as the model converges to a stationary point (Section 2.2). The wiki's [[Sharpness (definition)|sharpness]] is the largest Hessian eigenvalue.
- **[[Progressive sharpening]].** The asymmetric model, with two parameters and one output, is a setting in which the curvature rises from below to a neighbourhood of $2/\eta$; the phenomenon in networks is the subject of [[Progressive sharpening]].
- **[[Catapult mechanism]].** The symmetric model is the catapult in the language of the quadratic expansion; the mechanism itself, with its three phases and its maximum learning rate, is the subject of [[Catapult mechanism]].

## What it leaves out

The page is about the quadratic approximation, and the approximation is the point.

- **It is local.** The expansion is taken at a point, and the model says nothing about how the expansion changes along the trajectory. The transformer experiment refits the expansion at every checkpoint, and measures how long one fit lasts; that window is the empirical content of the model, not a global description of training ([[meterez2026defense]], Section 3.3).
- **It is a model of the objective, not of the network.** The quadratic model of the loss can describe any objective near a point, but it does not say which objective a network has; the second-order regression model fixes the form of the output and the loss, not the data, the initialization or the network whose expansion it is.
- **The proved statements are for the squared loss and gradient descent.** The edge-of-stability theorem and the catapult statement are for full-batch gradient descent on a squared loss. The transformer experiment uses Adam and the cross-entropy loss, but it is an empirical finding, not a theorem. Classification losses, momentum, adaptive preconditioners and stochastic gradients are outside the proved statements.
- **Feature learning is not analysed.** The source of the second-order model says that its analysis has not touched feature learning, and that understanding how the quadratic term mediates the relation between the residual and the kernel is future work ([[agarwala2022second]], Section 5.2).
