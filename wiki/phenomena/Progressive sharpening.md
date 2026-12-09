---
type: phenomenon
summary: "In full-batch training the sharpness tends to rise throughout training for as long as training stays stable."
home:
  - "[[Phenomena]]"
  - "[[Training dynamics]]"
prerequisites: ["[[Gradient descent]]"]
frameworks: []
models: []
status: partial
image: "edge-of-stability-sharpness"
review: draft
---

> [!claim]
> For as long as full-batch gradient descent on a neural network is stable — its sharpness, the largest eigenvalue of the Hessian of the training loss, is below $2/\eta$ — the sharpness tends to rise throughout training, until it reaches the edge of stability.

**Progressive sharpening** is the tendency, observed in full-batch training, of the sharpness — the largest eigenvalue $\lambda_{\max}(H)$ of the Hessian of the training loss — to increase while the sharpness is still below the stability threshold $2/\eta$, where $\eta$ is the step size. [[cohen2021gradient]] named the phenomenon and reported it across fully connected, convolutional, residual and transformer networks; [[jastrzebski2020]] first conjectured it, as Assumption 4 of its model of the early phase of training, a model that also assumes the batch size is small compared to the number of training examples. The phenomenon matters because it carries the sharpness to the threshold: [[cohen2021gradient]] reports that for standard networks on CIFAR-10 the step sizes that avoid it are so small as to be completely unreasonable, so at all reasonable step sizes gradient descent enters the [[Edge of stability]]. The observations are for full-batch gradient descent and its gradient-flow limit; [[jastrzebski2020]] states its conjecture for stochastic gradient descent and runs no full-batch experiments.

```widget
id: edge-of-stability-sharpness
caption: The sharpness of the training loss of a small tanh network during full-batch gradient descent, from one start and at three learning rates. With the smallest learning rate the sharpness keeps rising, and this is the progressive sharpening that [[Sharpness rises throughout gradient descent training on CIFAR-10]] reports for neural network objectives. With each of the other two learning rates the sharpness rises past the threshold $2/\eta$ of that learning rate and then hovers around it, the edge of stability. The threshold is the one of [[Gradient descent diverges on a quadratic above the stability threshold]]. This is a simulation of a network with 16 hidden units on 12 training points.
```

## The phenomenon

The empirical finding of [[cohen2021gradient]] is stated in full in the result below.

![[Sharpness rises throughout gradient descent training on CIFAR-10]]

The rise is not monotone: [[cohen2021gradient]] writes that gradient descent can occasionally decrease the sharpness, especially at the beginning of training, but that these brief decreases are always followed by a return to continual increase. The paper illustrates the tendency on a fully connected network with two hidden layers of width 200 and tanh activations, trained on a subset of 5,000 examples from CIFAR-10 with mean squared error loss at the small step size $\eta = 2/600$, small enough that the sharpness stayed below $2/\eta$ for the entire run, stopped at 99% training accuracy: the sharpness rises continually apart from a brief dip at the beginning.

The conjecture is older than the name. [[jastrzebski2020]] states it as Assumption 4 of a model of the early phase of training: the spectral norm of the Hessian along its top eigenvector increases during training, and the distance to the minimum along that eigenvector decreases, unless increasing the spectral norm would make training unstable along it. The model also assumes a one-dimensional quadratic loss surface along that direction and a small batch size. The paper runs no full-batch experiments, so it does not observe the rise itself, and its experiments are with stochastic gradient descent. [[cohen2021gradient]] credits this assumption as the first conjecture of progressive sharpening and states that the focus on the complex setting of SGD in those papers made it impossible to substantiate the conjecture.

## The smallest model that shows it

[[cohen2021gradient]] observes the rise for gradient flow as well as for gradient descent, and [[damian2023self]] describes it as the gradient of the loss being negatively aligned with the gradient of the sharpness along the trajectory; neither source proves it for a network. [[cohen2021gradient]] derives its $2/\eta$ threshold from the quadratic Taylor approximation of the objective around a point: if any eigenvalue of the Hessian exceeds $2/\eta$, gradient descent would diverge when run on that quadratic. The paper does not say that the sharpness of a quadratic cannot rise; that point is this page's own.

The first proof the wiki records is for a two-layer linear network. [[li2022analyzing]] shows that under conditions on the data and on the targets, the sharpness of the loss increases strictly at every step of gradient descent until it reaches one over the step size.

![[The sharpness of a two-layer linear network rises under gradient descent]]

The source defines the sharpness as the largest eigenvalue of the Gram matrix $M(t)$, and the theorem proves that the largest eigenvalue of $M^\star(t)$ — the Gram matrix plus a second-order term — increases at every step; the paper says the top eigenvalue of $M^\star(t)$ approximates the sharpness. The proof also shows that the squared norm of the output layer grows while the residual shrinks. The proof reaches the threshold $1/\eta$ and not $2/\eta$, and requires the width to grow like the square of the number of samples; the source lists the extension to $2/\eta$ and to nonlinear networks as open.

## Explanations

[[cohen2021gradient]] states that it does not know why progressive sharpening occurs. [[damian2023self]] takes the rise as an assumption and explains what follows from it, and [[li2022analyzing]] proves the rise in one solvable setting. None of the three explains the origin of the phenomenon.

### The assumption of [[damian2023self]]

[[damian2023self]] assumes that along the constrained trajectory — projected gradient descent on the set where the sharpness is at most $2/\eta$ and the gradient has no component along the top Hessian eigenvector — the gradient of the loss is negatively aligned with the gradient of the sharpness. The paper states the assumption for gradient descent at any learning rate, and illustrates the dynamics on full-batch runs.

![[Progressive sharpening along the constrained trajectory]]

The paper builds its self-stabilization analysis on this assumption: it takes the rise below $2/\eta$ as given, and shows that once the iterates move far along the top eigenvector, the cubic term of the loss pushes the sharpness back below $2/\eta$. The paper verifies the assumption numerically on an MLP, a CNN, a ResNet18 and a transformer, and leaves its origin to future work. The assumption is a condition on the run rather than on the setup: it says what the trajectory does, which no one chooses.

### The proof of [[li2022analyzing]]

For the two-layer linear network, the source proves the rise by tracking the dynamics of the residual through the eigendirections of the data Gram matrix: the residual converges independently in each eigendirection, the squared norm of the output layer grows, and the sharpness grows with it. The conditions include [[Bounded spectrum of the data Gram matrix|bounded spectrum of the data Gram matrix]], [[Targets aligned with the data Gram matrix|targets aligned with it]], [[Mild overparameterization in the width|mild overparameterization in the width]] and a [[Symmetric initialization of a two-layer linear network|symmetric initialization]]. The proof shows that the squared norm of the output layer weight grows and that the sharpness grows with it (Lemma C.6); the paper's discussion names the change of the output layer weight a major driving force but leaves other factors open.

## How robust is it?

The observation is reported across a broad set of architectures and tasks, but it has several qualifications, all from [[cohen2021gradient]].

- **Loss function.** With cross-entropy loss the sharpness typically drops at the end of training, while the largest eigenvalue of the neural tangent kernel still rises; the paper explains the drop by the second derivative of the cross-entropy loss becoming small as the margins grow.
- **Architecture and data.** For wider networks, for shallower networks, or for easier or smaller datasets, the sharpness rises to a lesser degree, and the rise vanishes in the infinite-width limit under the NTK parameterization.
- **Non-differentiable components.** With ReLU or hardtanh activations the second-order Taylor approximation is a poor local model, and instability can begin when the sharpness is a little below $2/\eta$.
- **Stochastic gradient descent.** The characterization is for full-batch gradient descent. [[jastrzebski2020]] states its conjecture for SGD, where the situation remains murky; [[cohen2021gradient]] reports that under SGD the sharpness does not settle at a fixed value in the same way.

## What is not understood

- **Why the sharpness rises.** [[cohen2021gradient]] writes that it does not know why progressive sharpening occurs, or whether sharp solutions differ in an important way from others. [[damian2023self]] assumes the phenomenon along the constrained trajectory and leaves its origin to future work.
- **The threshold of the proof.** The proof of [[li2022analyzing]] reaches the sharpness $1/\eta$ and not $2/\eta$, and holds for a two-layer linear network with a specific initialization and a width that grows like the square of the number of samples. Whether the rise holds for nonlinear networks, and up to $2/\eta$, is open.
- **Stochastic gradient descent.** The conjecture of [[jastrzebski2020]] is for SGD, where the situation remains murky, and no source proves the rise under SGD.

## See also

- [[Edge of stability]], for the regime the sharpness enters when it reaches the threshold.
- [[Self-stabilization]], for the feedback loop that keeps the sharpness near $2/\eta$.
- [[Hessian spectrum]], for the curvature of the loss and its largest eigenvalues.
