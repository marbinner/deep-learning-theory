---
type: phenomenon
summary: "In full-batch training the sharpness rises until it reaches two over the step size and then hovers there."
aliases: [EoS]
home:
  - "[[Phenomena]]"
  - "[[Training dynamics]]"
prerequisites: ["[[Gradient descent]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> In full-batch gradient descent on neural networks, the sharpness rises until it reaches twice the inverse of the step size, and then stays at or just above that value while the training loss keeps falling non-monotonically.

**Edge of stability** is the regime that full-batch gradient descent enters when the sharpness — the largest eigenvalue of the Hessian of the training loss — reaches the value $2/\eta$, where $\eta$ is the step size. [[cohen2021gradient]] reported it across fully connected, convolutional, residual and transformer networks, and the paper names the preceding rise [[progressive sharpening]]. The regime matters because classical analyses of gradient descent assume the sharpness is below $2/\eta$: at that value the descent lemma no longer guarantees that a step decreases the loss, and the usual rule for choosing a step size from the sharpness becomes nearly impossible to satisfy with a fixed step size. The observations are for full-batch gradient descent; the paper reports that stochastic gradient descent behaves differently.

```widget
id: edge-of-stability-sharpness
caption: The sharpness of the training loss of a small tanh network during full-batch gradient descent, from one start and at three learning rates. With the smallest learning rate the sharpness keeps rising. With each of the other two it rises past the threshold $2/\eta$ of that learning rate, falls back when the loss rises, and climbs again: a saw-tooth around the threshold. [[Full-batch gradient descent reaches the edge of stability]] reports that the sharpness rises to $2/\eta$ and then hovers at or just above it, for many architectures and tasks, among them a one-hidden-layer tanh network on a synthetic regression task. The threshold is the one of [[Gradient descent diverges on a quadratic above the stability threshold]]. This is a simulation of a network with 16 hidden units on 12 training points. The switch shows the training loss, which no longer falls at every step once the threshold is reached.
```

## The phenomenon

The empirical finding of [[cohen2021gradient]] is stated in full in the result below.

![[Full-batch gradient descent reaches the edge of stability]]

[[cohen2021gradient]] reports the same pattern on eleven architectures and two loss functions at a fixed task, and on standard architectures on the full CIFAR-10 training set, a transformer on WikiText-2, deep linear networks and a synthetic regression task. It finds that the value $2/\eta$ is not a sharp ceiling: for mean squared error the sharpness hovers a tiny amount above it, while for cross-entropy the gap is small but larger. With Polyak or Nesterov momentum the same behaviour occurs at the maximum stable sharpness the paper derives for the algorithm.

[[cohen2021gradient]] is careful that the observation is not that the loss increases: the loss falls over long timescales, but not at every step. The paper distinguishes this from the monotone decrease that a quadratic objective would give below the threshold. It also reports that step sizes small enough to keep the sharpness below $2/\eta$ are much slower, so that on standard networks the edge of stability is the usual regime rather than a special one.

Earlier work had seen parts of the picture. [[cohen2021gradient]] notes that Wu et al. observed that the sharpness at the solution reached by full-batch gradient descent was approximately $2/\eta$, and that Jastrzębski et al. conjectured a stability condition that reduces to the same threshold for full-batch gradient descent; it also says Jastrzębski et al. ran no full-batch experiments and so did not observe the edge of stability. The paper's own contribution is the systematic measurement of the sharpness and loss across architectures and tasks.

## The smallest model that shows it

[[cohen2021gradient]] derives the threshold from the quadratic case, where the calculation is exact.

![[Gradient descent diverges on a quadratic above the stability threshold]]

In the quadratic case analysed by [[cohen2021gradient]], the Hessian is constant, so its eigenvectors are the same at every step. In the eigenvector basis the coordinates evolve independently: for the coordinate along an eigenvector with eigenvalue $a$, the deviation from its fixed point is multiplied by $1-\eta a$ at every step. If $a>2/\eta$, then $1-\eta a<-1$, and the coordinate oscillates with growing magnitude. If $0<a<2/\eta$, then $-1<1-\eta a<1$ and the coordinate converges; if $a<0$, then $1-\eta a>1$ and the coordinate diverges along the eigenvector. The value $2/\eta$ is therefore the stability threshold of gradient descent on a convex quadratic, and it is the value that the sharpness approaches in the neural network experiments.

A neural network objective is not quadratic. [[cohen2021gradient]] tests what happens if, at an iterate, gradient descent is replaced by gradient descent on the quadratic Taylor approximation around that iterate. Before the sharpness reaches $2/\eta$, the approximation tracks the real training loss closely. At the edge of stability it diverges quickly, while gradient descent on the real objective continues to make progress. The paper concludes that the behaviour at the edge of stability is not captured by the quadratic approximation. The self-stabilization analysis below starts from the cubic term that the quadratic approximation leaves out.

## Explanations

[[damian2023self]], [[arora2022understanding]] and [[ahn2022understanding]] analyse the regime in different settings. They do not all prove the same statement, and the page reports each in its own setting.

### Self-stabilization

The first step of the explanation in [[damian2023self]] is an identity for the derivative of the sharpness.

![[Gradient of the sharpness is the third derivative along the top eigenvector]]

The identity says that a displacement along the top eigenvector changes the sharpness, and that the direction of the change is the third derivative of the loss along that vector. [[damian2023self]] uses it as follows. While the sharpness is below $2/\eta$, gradient descent moves in a direction that increases it. Once it crosses $2/\eta$, the iterates grow along the top eigenvector, as they would on a quadratic. But as they grow, the cubic term pushes them in the direction that lowers the sharpness, until the sharpness falls back below $2/\eta$ and the iterates shrink again. The paper calls this negative feedback loop [[self-stabilization]], and describes it in four stages: progressive sharpening, blowup along the top eigenvector, self-stabilization, and return to stability.

[[damian2023self]] turns this picture into a proof under assumptions. It shows that, under conditions it states on the loss and on the trajectory, gradient descent stays close to projected gradient descent on the stable set: the parameters where the sharpness is at most $2/\eta$ and the gradient has no component along the top Hessian eigenvector. It verifies the conditions numerically on an MLP, a CNN, a ResNet18 and a transformer, and reports that its predicted dynamics track the loss, the sharpness and the distance from the constrained trajectory. The proof assumes a single unstable eigenvalue and progressive sharpening along the constrained trajectory; the paper leaves the case of several unstable eigenvalues and the origin of progressive sharpening to future work.

### A sharpness-reducing flow along the manifold of minimizers

[[arora2022understanding]] proves a sharpness-reducing effect for two related algorithms, normalized gradient descent and gradient descent on the square root of the loss.

![[Normalized gradient descent at the edge of stability reduces the sharpness]]

The result says that, after a first phase near gradient flow, the iterates oscillate across the manifold of minimizers and their projection onto the manifold follows a flow that decreases the largest Hessian eigenvalue. The mechanism is the finite step size: the update is not smooth at the manifold, and the overshooting across it produces a deterministic drift along the manifold. [[arora2022understanding]] proves the analogous statement for gradient descent on $\sqrt{\mathcal{L}}$ with a constant step size, and reports experiments that corroborate the predicted behaviour. The paper presents this as an implicit bias that requires a finite step size and does not exist in the gradient flow limit.

### Why the iterates need not reach a stationary point

[[ahn2022understanding]] explains why gradient descent can keep making progress even though the sharpness is above the stability threshold.

![[Gradient descent cannot converge above the stability threshold]]

The theorem says that if every stationary point has a negative Hessian eigenvalue or a largest eigenvalue above $2/\eta$, then for almost every initialization gradient descent does not converge to any stationary point. In a network, stationary points with low sharpness may be absent: [[ahn2022understanding]] shows that a loss with weight decay whose network is positively homogeneous in some of its parameters has no stationary point when those parameters are nonzero. The paper also illustrates how activation functions can create a compact forward-invariant set near the minimum, so that the iterates stay bounded and continue to decrease the loss even while they oscillate. It measures the relative progress ratio — the loss change of a step divided by the step size times the squared gradient norm — and finds that it oscillates around zero in the unstable regime, with the directional smoothness along the update close to $2/\eta$.

## How robust is it?

The observation is reported across a broad set of architectures and tasks, but it has several qualifications, all from [[cohen2021gradient]].

- **Loss function.** With cross-entropy loss the sharpness often drops near the end of training, as the margins of the predictions grow ([[cohen2021gradient]]). The paper explains this by the second derivative of the cross-entropy term becoming small when the margins are large.
- **Architecture and data.** For shallow or wide networks, or for easy or small datasets, the sharpness may rise only a little. Stable step sizes may then be reasonable, and the range of step sizes that enter the edge of stability may be small.
- **Non-differentiable components.** With ReLU or hardtanh activations, instability sometimes begins when the sharpness is a little below $2/\eta$, which the paper attributes to the second-order Taylor approximation being a poor local model when an activation switches case.
- **Batch normalization.** With batch normalization and very small step sizes, the sharpness at the iterates can plateau below $2/\eta$ even though the sharpness between iterates is above it.
- **Momentum.** With Polyak or Nesterov momentum the threshold is the maximum stable sharpness of the algorithm, not $2/\eta$; the paper derives both values and observes the sharpness rise to them.
- **Stochastic gradient descent.** The characterization is for full-batch gradient descent. During SGD the sharpness does not settle at a fixed value; the trajectory is heavily influenced by the step size and batch size, with smaller batches leading to lower sharpness. The paper also reports that SGD acclimates to its step size and batch size, so that an update sometimes increases and sometimes decreases the loss in expectation, while a smaller step size or larger batch size would decrease it.

[[cohen2021gradient]] also reports that, in its experiments, larger step sizes at the edge of stability converge faster than stable step sizes. [[damian2023self]] reports that, in one standard setting, full-batch gradient descent generalizes better with larger step sizes, and says that this suggests larger learning rates may improve generalization by reducing the sharpness. [[cohen2021gradient]] does not claim that sharpness is related to generalization.

## What is not understood

- **Why progressive sharpening occurs.** [[cohen2021gradient]] writes that it does not know why the sharpness tends to increase, or whether sharp solutions differ in an important way from others. [[damian2023self]] assumes progressive sharpening along the constrained trajectory and leaves its origin to future work.
- **Several unstable eigenvalues.** [[cohen2021gradient]] reports that the top few Hessian eigenvalues each rise and then plateau near $2/\eta$. [[damian2023self]] analyses a single unstable eigenvalue, and reports that the dynamics appear more chaotic when several eigenvalues are unstable.
- **Stochastic gradient descent.** The precise characterization is for full-batch gradient descent. [[cohen2021gradient]] leaves open how the edge-of-stability intuition carries over to SGD, and [[damian2023self]] lists the correct notion of stability for SGD as an open question. [[ahn2022understanding]] extends a relative-progress relation to SGD but does not give the full picture.
- **Step-size selection.** [[cohen2021gradient]] argues that the usual rule of setting the step size from the sharpness is incompatible with a fixed step size that enters the edge of stability, and that how to set the step size in practice remains open.
- **The relation between the explanations.** The self-stabilization analysis, the sharpness-reducing flow and the non-convergence argument are proved in different settings.

## See also

- [[Progressive sharpening]], for the rise of the sharpness before the threshold.
- [[Self-stabilization]], for the feedback loop that keeps the sharpness near $2/\eta$.
- [[Implicit gradient regularization]], for the modified objective that a finite step size induces.
- [[Hessian spectrum]], for the curvature of the loss and its largest eigenvalues.
