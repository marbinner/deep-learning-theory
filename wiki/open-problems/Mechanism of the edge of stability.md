---
type: open-problem
summary: "A proof of progressive sharpening and self-stabilization for realistic architectures and losses."
home: "[[Open problems]]"
prerequisites: ["[[Edge of stability]]", "[[Self-stabilization]]"]
status: open
review: draft
---

> [!open]
> Why does full-batch gradient descent on a neural network drive the sharpness of the training loss to $2/\eta$ and keep it there, and can the two halves of this mechanism — progressive sharpening before the threshold and self-stabilization around it — be proved from checkable conditions for the architectures and losses that are trained in practice?

## The question

The sources that this page cites do not state the question as one conjecture. What a solution would have to establish is narrower than the empirical regularity and can be written as two statements, one for each half of the mechanism.

1. **Progressive sharpening.** For a named architecture, a named loss and a step size in a stated range, from an initialization in a stated set, the sharpness $\lambda_{\max}(H)$ increases along the gradient descent iterates until it reaches $2/\eta$, and the increase lasts for a non-negligible part of training.
2. **Self-stabilization.** Once the sharpness has reached $2/\eta$, it stays in a band around the threshold, and the training loss decreases over long timescales although it may not decrease at every step.

The empirical statement is [[Full-batch gradient descent reaches the edge of stability]]. None of the sources that this page cites states a theorem with both halves for a network whose width and depth are not taken to a limit, whose loss may have more than one unstable Hessian eigenvalue, and whose activation may fail to be twice differentiable. The partial results below supply one half or the other in a restricted setting, or both in a model that is not a practical network; each says where it stops.

## What is known

[[cohen2021gradient]] reports the phenomenon across architectures and tasks, and the threshold has an exact meaning on a quadratic.

```widget
id: edge-of-stability-sharpness
caption: The sharpness of the training loss of a small tanh network during full-batch gradient descent, from one start and at three learning rates. With the smallest rate the sharpness keeps rising; with each of the other two it rises past the threshold $2/\eta$ of that rate and hovers around it. This is a simulation of a network with 16 hidden units on 12 training points. The rise and the hovering are the behaviour that [[Full-batch gradient descent reaches the edge of stability]] reports for neural network objectives; the threshold is the one of [[Gradient descent diverges on a quadratic above the stability threshold]].
```

![[Full-batch gradient descent reaches the edge of stability]]

![[Gradient descent diverges on a quadratic above the stability threshold]]

On a quadratic the eigen-directions of the Hessian evolve independently and the one with eigenvalue above $2/\eta$ diverges. A network objective is not quadratic, so this calculation does not show that the sharpness of a network stops at the threshold; it identifies the value that the threshold has.

The local mechanism around the threshold is the one of [[Self-stabilization]]. If the top Hessian eigenvalue is unique, the gradient of the sharpness is the third derivative of the loss along the top eigenvector:

![[Gradient of the sharpness is the third derivative along the top eigenvector]]

[[damian2023self]] turns this identity into a proof that gradient descent tracks projected gradient descent on the set where the sharpness is at most $2/\eta$:

![[Gradient descent tracks projected gradient descent at the edge of stability]]

![[The predicted dynamics track the loss, the sharpness and the deviation from the constrained trajectory]]

[[damian2023self]] proves the statement locally and conditional on the run: the theorem assumes a single unstable eigenvalue with an eigengap, bounds on the third derivative of the loss and on its Lipschitz constant, an alignment condition on the gradient of the sharpness, non-worst-case behaviour of the second and third derivatives orthogonal to the top eigenvector, and [[Progressive sharpening along the constrained trajectory]]. The source verifies these conditions numerically on an MLP, a CNN and a transformer, and on a ResNet18, where it reports that the bound on the derivatives of the loss is often violated; it leaves the case of several unstable eigenvalues and the origin of progressive sharpening to future work. It therefore proves the second half of the mechanism under an assumption that contains the first half, in a setting that is not proved for a network.

[[li2022analyzing]] proves progressive sharpening in a wide two-layer linear network:

![[The sharpness of a two-layer linear network rises under gradient descent]]

That result reaches the sharpness $1/\eta$, not $2/\eta$, and it needs a width $m=\Omega(n^2/\lambda_{\min}(X^\top X)^2)$ and a step size below the stability threshold; [[li2022analyzing]] writes that extending the rise to $2/\eta$ is open. It is a proof of the first half in a model that is linear and much wider than the data.

[[arora2022understanding]] and [[ahn2022understanding]] explain the edge in further settings. For normalized gradient descent on a smooth loss whose minimizers form a manifold, the second phase follows a flow on the manifold that lowers the sharpness:

![[Normalized gradient descent at the edge of stability reduces the sharpness]]

That is a statement about normalized gradient descent, not about gradient descent on the loss with a constant step size. And for a twice differentiable loss whose stationary points all have a negative curvature or a sharpness above $2/\eta$, and whose gradient descent map sends measure-zero sets to measure-zero sets and has no Hessian eigenvalue equal to $1/\eta$ at a stationary point, [[ahn2022understanding]] shows that gradient descent reaches no stationary point from almost every initialization:

![[Gradient descent cannot converge above the stability threshold]]

The statement says why the iterates need not settle at a stationary point above the threshold; it does not say that the sharpness hovers there.

A more recent account derives the threshold without a trajectory assumption. [[litman2026origin]] defines a functional on consecutive iterates whose criticality conditions reproduce the gradient descent update, and sums the one-step loss change along the trajectory. The weighted deviations of the curvature from $2/\eta$ telescope to the total loss change:

![[The weighted curvature of gradient descent concentrates at two over the step size]]

In the same account, above the threshold the step norm grows geometrically, so a bounded trajectory cannot remain there:

![[A gradient descent step above the stability threshold grows geometrically]]

The two statements of [[litman2026origin]] hold for any twice continuously differentiable loss bounded below, any step size and any number of steps, and name no data, model or initialization. They show that the curvature is forced toward the threshold from any initialization, and that on a bounded trajectory it cannot stay above it. The forcing is a statement about the directional curvature along the steps, not about the sharpness of a particular network, and the source states that it does not predict how long the system spends near $2/\eta$ or how the loss decreases in the edge-of-stability phase.

The two halves have also been proved together for a minimalist model. [[liu2025minimalist]] takes a width-one two-layer linear network with a two-dimensional Gaussian input, one feature relevant to the response and one irrelevant feature of larger scale, trained on the population squared loss by gradient descent with a clipped update on the irrelevant coordinate. For a step size in a stated range and an initialization in an explicit set, the paper proves a phase in which the sharpness rises past $2/\eta$ and a phase in which it falls back, and demonstrates the alternation empirically (Figure 1); it also proves that the loss converges with the sharpness ultimately bounded by a value arbitrarily close to $2/\eta$ from above. The proof covers the whole trajectory, but only this model, its input distribution, its clipped update and its initialization set.

## What a solution would have to show

A solution would have to prove both statements of [[#The question]] for a named architecture and a named loss that are not a model system, under conditions that a reader can check without running the training; the sources above show what is missing from each of them. Concretely, it would have to reach the following.

- **Name a practical architecture and a practical loss.** A finite-width, finite-depth network — for example a fully connected network on a standard regression or classification task — with the loss that is trained in practice, rather than a two-layer linear network, a scalar network or a model with a width that grows with the sample size.
- **Do not assume either half.** The proof must not assume progressive sharpening along a constrained trajectory, and it must not assume that only one Hessian eigenvalue is unstable. Those are the conditions that the existing general proofs take as hypotheses, and they are what the question asks to derive.
- **Cover non-smooth activations or state the smoothing.** The forcing theorems of [[litman2026origin]] need a twice differentiable loss; a rectified linear network does not have one. A solution either treats the non-differentiable points or states which smoothed loss it proves the statement for.
- **Handle several unstable eigenvalues.** [[damian2023self]] assumes one and reports more chaotic dynamics when several are unstable, while [[cohen2021gradient]] reports that the top few eigenvalues each rise and then plateau near $2/\eta$.
- **Give the timescale and the band.** A proof that the sharpness reaches $2/\eta$ eventually is weaker than one that says over how many steps it rises, how wide the band around $2/\eta$ is, and over what timescale the loss decreases. The empirical statements report a band and a long-timescale decrease; the proofs above state one or the other, not both, for a network.

A solution that only extends the wide two-layer result to a second width, or only proves the forcing bound for a smoother loss, would not settle the question. What the results above leave out is exactly the combination of a practical architecture, the two halves in one theorem, and checkable conditions.

## Approaches tried

**A general loss with a constrained trajectory** ([[damian2023self]]). The mechanism is the cubic term of the loss: once the iterates grow along the top eigenvector, the third derivative pushes them toward lower sharpness, and the trajectory tracks projected gradient descent on the stable set. It went as far as a local theorem with a quantitative prediction of the loss, the sharpness and the deviation, verified numerically on four architectures. It stops at the assumption of progressive sharpening along the constrained trajectory, at a single unstable eigenvalue, and at a local horizon of $O(\varepsilon^{-1})$ steps.

**Wide two-layer linear networks** ([[li2022analyzing]]). The paper tracks the residual in each eigendirection of the data Gram matrix and proves that the sharpness rises strictly at every step until it reaches $1/\eta$. It went as far as a non-asymptotic proof of progressive sharpening for a neural network objective. It stops at a width $m=\Omega(n^2)$, at a step size below the stability threshold, and at the value $1/\eta$ rather than $2/\eta$; the paper names the extension to $2/\eta$ as open.

**A sharpness-reducing flow on the manifold of minimizers** ([[arora2022understanding]]). For normalized gradient descent, and for gradient descent on the square root of the loss, the iterates oscillate across the manifold of minimizers and their projection follows a flow that decreases the largest Hessian eigenvalue. It went as far as a proof of the flow and experiments that corroborate it. It stops at a normalized or square-root step and at a manifold of minimizers; it is not a statement about plain gradient descent on the loss.

**Non-convergence above the threshold** ([[ahn2022understanding]]). The paper shows that if every stationary point has a negative curvature or a sharpness above $2/\eta$, then gradient descent converges to no stationary point from almost every initialization, and illustrates how a compact forward-invariant set can keep the iterates bounded. It went as far as an explanation of why progress can continue above the threshold. It stops short of a positive statement about the trajectory: it does not prove that the sharpness hovers at $2/\eta$, nor that the loss decreases over long timescales.

**The edge coupling** ([[litman2026origin]]). The paper sums a one-step loss-change identity over the trajectory and localizes the step-averaged curvature to the true Hessian at an interior point of each step, which forces curvature toward $2/\eta$ without a trajectory assumption. It went as far as exact forcing of the curvature and a classification of fixed points and period-two orbits; the bifurcation analysis is for two-layer linear networks. It stops at a twice differentiable loss bounded below and at a statement about curvature, not about the sharpness of a practical network or the time spent near the edge.

**Minimalist examples** ([[liu2025minimalist]]). The paper proves progressive sharpening and self-stabilization along the entire trajectory for a width-one two-layer linear network with a two-dimensional Gaussian input, a clipped update and an explicit initialization set. It went as far as both halves of the mechanism in one model, with a non-asymptotic description of the trajectory. It stops at that model, at a population loss, and at the step size range and initialization set that the paper states.

None of these is a proof for a practical architecture and loss. The general proofs assume one half or the other, the forcing theorem names no network, and the model that proves both is a width-one linear network on a two-dimensional input.
