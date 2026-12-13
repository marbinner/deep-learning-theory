---
type: concept
summary: "Residual networks as discretizations of a continuous-depth flow."
home: "[[Architectures]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A neural ODE reads a stack of residual layers as one step of a numerical scheme and takes the continuum limit as its model: the output of the network is the solution at a fixed time of the ordinary differential equation its layers discretize, evaluated by a black-box solver, trained by the adjoint sensitivity method at constant memory in the depth, and, read as a continuous-time flow, having a log-density whose rate is minus the trace of the Jacobian of its velocity field. The limits are the subject of [[Infinite-depth limits]]; what this page collects is the model family itself and what is proved, measured and left open for it.

**Neural ODEs** are the family of networks whose output is the solution of an initial value problem rather than the last of a sequence of layers. [[chen2018neuronal]] introduced them by reading the residual recursion $h_{t+1} = h_t + f(h_t, \theta_t)$ as one step of an explicit Euler scheme and defining the network as the flow of the differential equation that scheme discretizes ([[ODE network]]); the family carries their name. Two results of that paper make the model train and give it a density: the [[Adjoint sensitivity method]], which computes the gradient of a loss of the solver's output by solving an augmented ordinary differential equation backwards in time at constant memory, and the instantaneous change of variables ([[The log-density of a continuous-time flow changes at the trace of the Jacobian]]), which makes a continuous normalizing flow — the flow read as a map from noise to data — trainable by maximum likelihood. The family has since grown in three directions, each a statement note on this page: the same recursion with shrinking random parameters has a stochastic limit at initialization ([[An infinitely deep residual network at initialization converges to a diffusion process]], [[peluchetti2019infinitely]]), the controlled differential equation driven by the data path represents every model whose vector field reads the data directly and more ([[A neural controlled differential equation represents every model whose vector field reads the data directly, and more]], [[kidger2020neural]]), and the maximum-likelihood objective of the flow has maximizers whose dynamics are too irregular for an adaptive solver, which two penalties hold down at a fixed likelihood ([[Regularizing the flow of a neural ODE cuts its training time at a fixed likelihood]], [[finlay2020train]]). The limits themselves are the subject of [[Infinite-depth limits]]; this page is the model family and what it has been shown to do.

## Intuition

A stack of residual layers is the recursion

$$h_{t+1} = h_t + \Delta t\, f(h_t, t, \theta_t), \qquad \Delta t = T/L,$$

with $L$ layers on a time interval of fixed length $T$. This is one step of the explicit Euler scheme for the ordinary differential equation

$$\frac{\mathrm{d}h(t)}{\mathrm{d}t} = f(h(t), t, \theta), \qquad h(0) = h_0,$$

which is why [[chen2018neuronal]] read the recursion as "an Euler discretization of a continuous transformation" (Section 1, Eq. (1)). Shrink the step and let the layers go, and the stack becomes the flow itself: the output of the network is the state $h(T)$ at the fixed terminal time, and a solver — not a sequence of layers — evaluates it. The layer index disappears from the model, and with it the memory cost that grows with depth: nothing of the forward pass is stored, and the gradient is a second, backwards solve.

The same recursion has a second reading, in which the parameters are random and shrink with the depth. [[peluchetti2019infinitely]] make the increments of the weight and bias processes of a residual block shrink like the square root of the layer step, and the state of the network converges in law, at initialization, to a diffusion process whose drift and diffusion are built from the first two derivatives of the activation at zero ([[An infinitely deep residual network at initialization converges to a diffusion process]]). The source's own deterministic-limit case is a homogeneous activation: for a positively homogeneous activation with scaling exponent one, the stochastic limit recovers the deterministic limit of [[chen2018neuronal]]. What that deterministic limit is for the network as a whole — the law of the infinitely deep network before training — is a reading of this wiki, not a claim of the source. A third reading keeps the step at one and reads the architecture as the numerical scheme it implements: [[lu2018beyond]] map ResNet to forward Euler, PolyNet to backward Euler, FractalNet to a second-order Runge-Kutta scheme and RevNet to forward Euler for a coupled system, and design a two-step linear multi-step architecture from the dictionary. The framework that collects the three readings is [[Infinite-depth limits]]; the model family this page is about is the first of them.

What the family does not say is what training does. Every theorem on this page is a statement about the network as a function — its flow, its limit, its representational content — and none is a statement about the loss it is trained on; what measurement says about training is in the section "Evidence and limits" below.

> [!notation]
> - $h$ — the state of the network or of its flow: $h_t$ at layer $t$, $h(t)$ at time $t$, with $h_0$ and $h(0)$ the input and $h_L$ and $h(T)$ the output; the state of the diffusion limit is $u_t$.
> - $T$ — the terminal time of the flow, held fixed as the depth grows.
> - $u_t$ — the state of the diffusion limit of [[An infinitely deep residual network at initialization converges to a diffusion process]] at time $t$; the states of the two models of [[A neural controlled differential equation represents every model whose vector field reads the data directly, and more]] are the same letter with their own declarations in that note.

## The smallest model that shows it

The smallest instance is the residual network itself with its step written out. An [[Euler-residual network]] of $L$ layers with step $\Delta t = T/L$ and a vector field $f$ that is Lipschitz continuous in the state and continuous in time computes, in the limit $L \to \infty$ at a fixed terminal time $T$, the time-$T$ map of the flow of $f$: the recursion is one step of the explicit Euler scheme, the local truncation error of a step is $O(\Delta t^2)$, the number of steps is $T/\Delta t$, and the global error is $O(\Delta t)$. This convergence is this wiki's own derivation of the correspondence [[chen2018neuronal]] state as the definition of their model — the recursion is "an Euler discretization of a continuous transformation" (its Section 1) — and the source itself states no convergence theorem for the layers (its Section 6, "Uniqueness"); the wiki files it as [[An Euler-residual network converges to the flow of its vector field as the depth grows]] on the page of [[Infinite-depth limits]], and this page uses the correspondence as its definition of the model.

The source acts on the correspondence: it replaces the six residual blocks of its MNIST network by one `ODESolve` module and reaches $0.42\%$ test error with $0.22$M parameters, against $0.41\%$ with $0.60$M for the ResNet it replaces ([[chen2018neuronal]], Table 1). The number of function evaluations the solver requests is then a property of the input and the tolerance, not a hyperparameter of the architecture, and the source says it is "not clear how to define the 'depth' of an ODE solution" (Section 3, "Network Depth").

## Formal statement

The model is the definition the source gives of it:

![[ODE network]]

Training it is the second construction. The gradient of a loss of the solver's output is computed without backpropagating through the operations of the solver, by an augmented ordinary differential equation solved backwards in time:

![[Adjoint sensitivity method]]

The method costs memory that does not grow with the number of layers and computation that scales linearly with the problem size, at the price of a second solve: on the source's MNIST experiment the backward pass needs a median of about $0.8$ of the forward evaluations, for tolerances between $10^{-5}$ and $10^{-1}$ (Section 3, Figure 3c, corrected in version 6 of the paper).

The same flow, read as a transformation of a random variable, is a continuous-time flow, and its density is exact:

![[The log-density of a continuous-time flow changes at the trace of the Jacobian]]

The log-determinant of a discrete flow becomes a trace, the velocity field itself need not be invertible — uniqueness of the solution makes the transformation invertible — and the cost of the log-density is linear in the number of terms of the velocity field, where a determinant costs its cube. This is what makes a continuous normalizing flow a generative model that trains by maximum likelihood without partitioning or ordering the data dimensions ([[chen2018neuronal]], abstract).

## Evidence and limits

The limits of the recursion say what the model computes, and neither is a statement about training. With the parameters random and shrinking with the depth, the infinitely deep residual network at initialization is a diffusion:

![[An infinitely deep residual network at initialization converges to a diffusion process]]

The diffusion limit keeps its dependence on the input — the output distribution given the input converges to the transition density of the diffusion at the finite terminal time — which the i.i.d. initialization of a deep feedforward network loses:

![[The limit of an infinitely deep residual network keeps its dependence on the input]]

The limit is a prior, not a trained model, and both sources are explicit that training is not covered: [[peluchetti2019infinitely]] say that "results on forward propagation do not trivially translate to corresponding results on gradient back-propagation" (Section 5), and its only training statement is empirical, on MNIST with reparametrized gradients (Section 4.3). The stochastic limit also needs smooth activations and a non-explosive solution of the limiting equation ([[peluchetti2019infinitely]], Sections 2 and 3.4), and it is taken at a finite width $D$ and a fixed terminal time $T$.

When the data drives the flow, the time-driven equation is replaced by a controlled differential equation driven by the interpolated data path, and the two model classes differ in what they can represent:

![[A neural controlled differential equation represents every model whose vector field reads the data directly, and more]]

The containment is strict: the controlled equation reads the whole data path through its driver, while the data-driven ordinary differential equation reads it only pointwise in time, and the source's own neural controlled differential equation reaches $98.7\%$, $98.8\%$ and $98.6\%$ test accuracy on CharacterTrajectories with $30\%$, $50\%$ and $70\%$ of the observations dropped, against $95.4\%$, $96.0\%$ and $95.3\%$ for the ODE-RNN, at about an order of magnitude less memory ([[kidger2020neural]], Section 4.1, Table 1). The source is explicit that its model is roughly five times slower than recurrent models in its Python implementation (Section 6.3, "Speed of computation"), that the spline interpolation of the data path is not causal and rules out real-time use (Section 6.4), and that the adjoint method "should be used with care, as some systems are not stable to evaluate in both the forward and backward directions" (Section 3.4).

For the flow as a generative model, the maximum-likelihood objective has maximizers whose dynamics are too irregular for the adaptive solver, and the measurement is a training time at a fixed likelihood:

![[Regularizing the flow of a neural ODE cuts its training time at a fixed likelihood]]

The finding is empirical and measured on MNIST and CIFAR10, the two datasets the source compares, at this architecture and on the source's hardware; the kinetic-energy penalty is the Benamou–Brenier optimal-transport objective only for the population objective, not for the fitted model ([[finlay2020train]], Sections 3 and 4). The source reports that with the regularization a fixed-grid four-stage Runge-Kutta solver with step size $0.25$ suffices during training on MNIST and CIFAR10, where the reference FFJORD implementation needs the adaptive solver (Section 6).

The limits of the whole family are the limits of the limits: everything above is stated at a fixed terminal time $T$, at a finite width, and, for the stochastic limit, at initialization. What happens when the terminal time grows with the depth is a question no source addresses; what happens when the depth and the width both go to infinity is raised as future work by [[peluchetti2019infinitely]] (Section 5; Appendix C) and covered by no theorem ([[Infinite-depth limits]], "Where it stops working").

## Relation to other ideas

- **[[Residual connections]]** are the block the family is the limit of: a residual block is one step of an explicit Euler discretization of a flow, and this page is what the block becomes when the step is shrunk to zero ([[Residual connection]]).
- **[[Infinite-depth limits]]** is the framework that takes the same recursion to its limits and draws the comparison with [[Infinite-width limits]]; this page is the model family the framework's first limit defines.
- **[[Deep equilibrium models]]** are the fixed-point counterpart: the DEQ solves for the equilibrium of one layer and differentiates through the equation, while a neural ODE follows the trajectory of the flow from an initial state ([[bai2019deep]], Section 2). Both have constant training memory; the neural ODE pays for it with a second, backwards solve ([[chen2018neuronal]], Section 2), the DEQ with the root-finding iterations that reach its equilibrium ([[bai2019deep]], Section 3.1).
- **[[Normalizing flows]]** are the family the continuous-time flow belongs to: the instantaneous change of variables is the continuous-time change of variables of a flow, and the source shows that Euler's discretization of a continuous-time flow is a particular instance of a contractive residual flow ([[papamakarios2021normalizing]], Section 4.2.1).
- **[[Probability flow ODE]]** is the same mathematical object with a velocity field built from the score of a noised data distribution, the deterministic sampler of a [[Diffusion models|diffusion model]]; when the score is a neural network it is a neural ODE ([[song2021score]], Section 4.3).
- **What the page does not settle.** No statement on this page is about training: the convergence of the layers is a statement about the function, the diffusion limit is the prior at initialization, the containment theorem is about representational content, and the regularization result is a measurement. Whether gradient descent on the parameters of a neural ODE converges, to what, and how fast is not covered by any source, and the depth-and-width-together limit is a question no theorem answers.
