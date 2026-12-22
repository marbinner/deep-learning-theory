---
type: framework
summary: "Networks as discretized differential equations, and joint limits of depth and width."
home: "[[Frameworks]]"
prerequisites: []
review: draft
---

> [!claim]
> A stack of residual layers read as steps of one numerical scheme becomes, as the depth grows, either the flow of an ordinary differential equation — a continuous-depth network evaluated by a solver — or, when the parameters shrink with the depth, a diffusion process; a third reading keeps the depth finite and trains the network, and none of the three says what happens when the depth and the width go to infinity together, which is known for one class of residual networks over a fixed number of training steps.

**Infinite-depth limits** replace a stack of layers by the solution of a differential equation and ask what the network becomes as the number of layers goes to infinity at a fixed terminal time. The statement it produces is the correspondence the source states as the definition of its model: [[chen2018neuronal]] read the residual recursion as one step of an explicit Euler scheme and define the output of the network as the solution at time $T$ of the ODE it discretizes ([[An Euler-residual network converges to the flow of its vector field as the depth grows]], `rigor: heuristic`, the correspondence of the source with the convergence derived here); and the same recursion with random parameter increments that shrink like the square root of the layer step converges in law, at initialization, to the solution of an explicit stochastic differential equation whose drift and diffusion are built from the first two derivatives of the activation at zero ([[An infinitely deep residual network at initialization converges to a diffusion process]], [[peluchetti2019infinitely]], Theorem 3.1). The framework is the depth counterpart of the [[Infinite-width limits]]; this is this wiki's observation, not a claim of any source, but the two limits do share one fact the source states: the $D^{-1/2}$ width scaling of the weights is "the same scaling used to obtain Gaussian process limits in infinitely wide NNs" ([[peluchetti2019infinitely]], Section 3.3). Where the infinite-width limits take a width to infinity and freeze the features, these take a depth to infinity and keep the parameters; the limit is at a fixed terminal time, at initialization for the stochastic one, and at a finite width for both. A third reading of the same recursion, [[lu2018beyond]], takes the continuum limit as a design tool rather than as a theorem: it maps residual architectures to numerical schemes and builds a new one from a two-step linear multi-step method. For trained networks the depth limit is known in two forms: with a state and blocks of a fixed size ([[feng2026law]]), and with a hidden dimension that grows together with the depth ([[chaintron2026infinite]]).

## The idea

### One recursion, three readings

Every reading starts from the same recursion: a network whose state at layer $t$ is a vector $h_t$ in $\mathbb{R}^D$, and whose next layer adds a function of the current state,

$$h_{t+1} = h_t + \Delta t\, f(h_t, t, \theta_t).$$

This is the hidden-state recursion of a residual network with the layer step $\Delta t$ written out, and it is one step of the explicit Euler scheme for the ordinary differential equation

$$\frac{\mathrm{d}h(t)}{\mathrm{d}t} = f(h(t), t, \theta), \qquad h(0) = h_0 .$$

The three readings differ in what they do with the step. [[chen2018neuronal]] shrink the step and let the layers go, so that the network becomes the flow itself and a solver replaces the stack; [[peluchetti2019infinitely]] shrink the step and keep the layers, but make the parameters random and shrinking with it, so that the network becomes a diffusion; [[lu2018beyond]] keep the step at one and read the recursion as a scheme that a better scheme can replace. The first two are limits; the third is a dictionary.

![[Euler-residual network]]

### The flow limit: the network becomes a solver

Read as the continuum limit of its layers, a residual network is the flow of its own vector field. [[chen2018neuronal]] define the **ODE network** by dropping the layers altogether: the output is the solution at a fixed time $T$ of the initial value problem above, computed by a black-box differential equation solver that evaluates the vector field wherever it needs to ([[ODE network]]). The stack of layers is replaced by one call to a solver, and the gradient of the loss is computed by the adjoint sensitivity method — an augmented ordinary differential equation solved backwards in time — at a cost linear in the problem size and without backpropagating through the operations of the solver.

The limit is well posed under a Lipschitz condition on the field, which Picard's existence theorem then makes unique:

![[Lipschitz continuous flow]]

The correspondence between the recursion and the ODE is the source's; the convergence of the layers to the flow that follows from it is this wiki's derivation, recorded as [[An Euler-residual network converges to the flow of its vector field as the depth grows]].

### The diffusion limit: the network becomes a stochastic process

The same recursion has a second limit, in which the parameters are random and shrink with the depth. [[peluchetti2019infinitely]] study identity residual networks whose blocks are built from the increments of two diffusion processes — a matrix process for the weights and a vector process for the biases — so that the parameter distribution of a layer concentrates around the identity as the depth grows:

![[Shrinking parameter increments of residual blocks]]

Under regularity of the activation, the continuous-time interpolation of the state of the network converges in law to the solution of an explicit stochastic differential equation, whose drift and diffusion are built from the first two derivatives of the activation at zero and the covariance of the parameter increments:

![[An infinitely deep residual network at initialization converges to a diffusion process]]

The limit is a statement about the network at initialization: it is the prior of the infinitely deep network, and nothing is trained. Its clearest consequence is that the limit keeps its dependence on the input — the output distribution given the input converges to the transition density of the diffusion, which does not vanish as the depth grows:

![[The limit of an infinitely deep residual network keeps its dependence on the input]]

This is what the limit buys against the pathology of i.i.d. initializations: a deep feedforward network whose parameters do not shrink loses its dependence on the input and concentrates on restrictive families of functions ([[peluchetti2019infinitely]], Section 1, Figure 1). For the identity residual networks of Section 3, the non-vanishing input dependence is a consequence of Theorem 3.1, which holds under Assumptions 3.1 and 3.2: the output distribution given the input converges to the transition density of the diffusion, and as the terminal time is finite the dependence on the input does not vanish as the depth grows (Section 3.4, "Non-vanishing input dependency"). The same Section 3.4 notes that the outputs of two inputs are not perfectly correlated, and that "this remains true also in the parameterizations of Assumption 3.3 and Assumption 3.4", the fully i.i.d. parameterization.

### The scheme dictionary: architectures as numerical schemes

[[lu2018beyond]] take the same recursion and read it in the other direction: not as the limit of a stack but as a scheme that a stack implements. The residual block of ResNet is one step of the forward Euler scheme; PolyNet approximates the backward Euler scheme; FractalNet a second-order Runge-Kutta scheme; RevNet a forward Euler scheme for a coupled system. Each architecture is then a numerical method for one ordinary differential equation, and the methods can be compared by their error and stability. From this the authors design the LM-architecture, a two-step linear multi-step approximation of the same ODE, and explain its accuracy gain through the modified equation of its scheme. The continuum limit here is a design viewpoint, not a theorem: no convergence result for infinite depth is proved, and the paper names the infinite-layer continuum limit as future work.

## A worked example

The smallest setting that shows both limits is the identity residual network of [[peluchetti2019infinitely]] with one activation, the block activation, applied to the whole block, and fully i.i.d. shrinking parameter increments:

$$h_{t+\Delta t} = h_t + \varphi\bigl(\Delta \Gamma_t \, \psi(h_t) + \Delta \beta_t\bigr), \qquad \Delta \Gamma_t = \varepsilon_t \frac{\sigma_w}{\sqrt{D}} \sqrt{\Delta t}, \quad \Delta \beta_t = \zeta_t \sigma_b \sqrt{\Delta t},$$

with $\varepsilon_t$, $\zeta_t$ i.i.d. standard normal, $\Delta t = T/L$ and the terminal time $T$ fixed. (The symbols $\Gamma_t$, $\beta_t$, $\varepsilon_t$, $\zeta_t$ are the weight and bias diffusions and their unit increments, as named in [[Fully independent shrinking parameter increments]].)

![[Fully independent shrinking parameter increments]]

**The deterministic limit.** Freeze the parameters at their mean, zero, and the recursion is the Euler scheme for the flow of the field $f(h) = 0$: the state does not move, and the network computes the identity. This is this wiki's own observation: neither source computes the deterministic limit at zero parameters, and what the sources say is what happens at fixed values — with the parameters frozen at any fixed values, the stack of $L$ blocks is the Euler approximation of the flow of its field with step $\Delta t = T/L$, and the error is $O(\Delta t)$ — the statement of [[An Euler-residual network converges to the flow of its vector field as the depth grows]]. This is the reading [[chen2018neuronal]] act on: they replace the six residual blocks of their MNIST network by one `ODESolve` module and reach $0.42\%$ test error with $0.22$M parameters, against $0.41\%$ with $0.60$M for the ResNet it replaces ([[chen2018neuronal]], Table 1).

**The stochastic limit.** Let the parameters be random as above and let the activation be $\tanh$, so that $\varphi(0) = 0$ and $\varphi''(0) = 0$. Then [[An infinitely deep residual network at initialization converges to a diffusion process]] gives the limit of the interpolated state as

$$\mathrm{d}u_t = \varphi'(0)\Bigl(\frac{\sigma_w}{\sqrt{D}}\bigl\lVert \psi(u_t) \bigr\rVert \,\mathrm{d}\Xi_t + \sigma_b\, \mathrm{d}Z_t\Bigr) + \frac{1}{2}\varphi''(0)\Bigl(\sigma_b^2 + \frac{\sigma_w^2}{D}\bigl\lVert \psi(u_t) \bigr\rVert^2\Bigr) \mathrm{d}t,$$

a diffusion with a state-dependent diffusion coefficient and, for $\tanh$, a vanishing drift: the limit is a Brownian motion with diffusion $\varphi'(0)\bigl(\frac{\sigma_w}{\sqrt{D}}\lVert \psi(u_t) \rVert, \sigma_b\bigr)$ and no drift. The source checks this numerically at $L = D = 500$: the Euler discretization of the limiting equation matches the distribution of the network state at finite depth (Section 4.1), the outputs of two inputs stay far from perfectly correlated at that setting (Section 4.2, Figure 4, [[The limit of an infinitely deep residual network keeps its dependence on the input]]), and on MNIST the reparametrized gradients of the limiting parameterization train stably over all considered $L, D$ while standard gradients do not (Section 4.3).

**Where the two meet.** For a positively homogeneous activation such as ReLU, choosing the increment scaling $\gamma=1$, linear in the layer step, recovers the deterministic limit of Chen et al. ([[peluchetti2019infinitely]], Section 3.4). The source puts the two approaches side by side: it operates only on the distribution of the model parameters, where Chen et al. modify the recursion with a $\Delta t$ multiplicative term, and the two are equivalent for ReLU activations, where the SDE limit collapses to a deterministic ODE (Appendix C).

> [!notation]
> - $\gamma$ — the exponent of the layer step in the scaling of the parameter increments, as the source writes it in its Section 3.4 ("Non-smooth activations"): the increments of a positively homogeneous activation scale like $\Delta t^{\gamma}$, and $\gamma=1$ recovers the deterministic limit.

## What it has explained

### The architecture of a residual network is a numerical scheme

[[lu2018beyond]] read the residual block of ResNet as one step of the forward Euler scheme of an ODE (Section 2.1, Table 1), and the scheme dictionary compares the architectures of Table 1 by their numerical error and stability. It also explains the design of the LM-architecture: its gain over ResNet comes from the second-order term of its modified equation, which is an acceleration when the field is a gradient and a dispersive one when the field is an elliptic operator ([[lu2018beyond]], Section 2.2). The measurements behind this are the accuracy comparisons on CIFAR-10, CIFAR-100 and ImageNet of [[lu2018beyond]]: the 56-layer LM-ResNet is comparable to the 110-layer ResNet on CIFAR-10 (6.31 vs 6.37), and the 164-layer LM-ResNet is comparable to the 1001-layer ResNet on CIFAR-100 (22.90 vs 22.71, at 2.55M vs 18.88M parameters).

### Constant memory and input-adaptive depth

The flow limit turns depth into a continuous quantity and removes it from the memory budget: training an ODE-Net costs constant memory in the number of layers, because no intermediate quantity of the forward pass is stored, and the number of solver evaluations adapts to the input ([[chen2018neuronal]], Section 1). The source reports that the number of function evaluations grows during training on its MNIST experiment, presumably adapting to the increasing complexity of the model, and says that it is not clear how to define the depth of an ODE solution at all.

### The prior of an infinitely deep network

The diffusion limit gives the infinitely deep residual network a prior: the limit is the law of a diffusion process, and the network at finite depth agrees with the limit numerically at $L = D = 500$ (Section 4.1, Figure 2). This is the depth counterpart of the prior limit of the [[Infinite-width limits]], a comparison this wiki draws: both say what the network computes before training. The difference is what is frozen: the infinite-width limit freezes the features and lets the width grow, and the diffusion limit freezes the terminal time and lets the depth grow with shrinking parameters.

### What the limit keeps

The diffusion limit keeps the dependence on the input, and this is the property that the i.i.d. initialization of a deep feedforward network loses: its deep networks concentrate on restrictive families of functions and their outputs are perfectly correlated across inputs ([[peluchetti2019infinitely]], Section 1). The residual networks with shrinking increments do not, and the source reports that the reparametrized gradients of its limiting parameterization give a stable loss decrease over all considered values of $L$ and $D$ (Section 4.3).

## Where it stops working

### Training is not covered by the two limits, but is covered at depth

Both limits of the two sources above are statements about the network as a function, not about its training. The flow limit says nothing about the loss: the ODE-Net is trained by the adjoint method, and the source proves nothing about what gradient descent on its parameters converges to. The diffusion limit is explicitly at initialization — the limiting object is the prior — and the only training statement of [[peluchetti2019infinitely]] is empirical, on MNIST with one epoch and a reparametrized gradient; the paper says that "results on forward propagation do not trivially translate to corresponding results on gradient back-propagation" (Section 5).

[[feng2026law]] fills part of this gap for the trained network. It takes the same inverse-depth recursion, with the residual block kept at a fixed state and parameter dimension and the gradient flow rescaled by the depth so that the parameters make order-one displacements over order-one training times at every depth, and it proves what training such a network does as the depth grows. It first formulates a self-consistent continuum training dynamics — a path law whose depth marginals drive the continuum forward and adjoint states, which in turn drive the velocity field of the parameter paths — and proves its well-posedness. It then proves a quantitative law of large numbers for the trained network:

![[A trained residual network at fixed width converges to its continuum training dynamics with mean-square error of order one over the depth]]

and a functional central limit theorem for its fluctuations:

![[The trained residual network at fixed width has Gaussian fluctuations of order one over the square root of the depth in training time and depth]]

Together these say that the trained forward states converge in mean square to the continuum training dynamics with error of order one over the depth, uniformly over layers, over the inputs of the data support and over any fixed finite training-time interval, and that the fluctuations at the scale of the inverse square root of the depth are jointly Gaussian in training time and depth. What this does not cover is what the two limits above leave open: the terminal time is fixed and finite, the width and the parameter dimension of each block stay fixed (the averaging is over the composition of layers, not over neurons within a layer), and the joint limit in which the depth and the width both grow is not addressed.

### The terminal time is fixed, and the width is finite

Both limits hold at a fixed terminal time $T$ and, for the diffusion limit, at a finite width $D$. What happens when the terminal time grows with the depth is a different question that neither source addresses, and the doubly infinite limit in which the depth and the width both go to infinity is raised as future work by [[peluchetti2019infinitely]] (Section 5; Appendix C), with the observation that the order of the limits and the relative speed of $L$ and $D$ could affect the limiting dynamics. The experiments of that paper suggest a stochastic limit exists in that setting, and the wiki has no theorem for it. For another scaling, in which each block is divided by the depth itself, the joint limit is a theorem (see "Depth and width together" below).

### The stochastic limit needs smooth activations and a non-explosive solution

The diffusion limit needs the activation to be three times continuously differentiable with controlled growth of its second and third derivatives (the outer activation of Assumption 3.2), the inner activation to be locally bounded and twice continuously differentiable, and it needs the weak solution of the limiting equation to exist, be unique in law and non-explosive (Assumption 2.3, the source's Theorem 2.1); without the last condition the limit can diverge to infinity with positive probability ([[peluchetti2019infinitely]], Sections 2 and 3.4, "Explosive solutions"). ReLU is covered only through positive homogeneity, where the limit collapses to the deterministic one. The swish activation of the source's experiments does not satisfy the non-explosiveness condition, yet no divergent trajectory was observed in $10{,}000$ draws — a numerical observation, not a theorem.

### The scheme dictionary is an interpretation

The correspondence between an architecture and a numerical scheme is a reading that guides design, and the accuracy claims behind it are empirical comparisons on CIFAR and ImageNet, not theorems: [[lu2018beyond]] prove no convergence result for any architecture, and the stability condition on the trainable scalars of the LM-architecture is observed rather than proved. The weak-approximation results for stochastic training rest on moment conditions on the injected noise that the paper states but does not connect to the accuracy of a trained network.

### Depth and width together

The limits above and the [[Infinite-width limits]] are taken one at a time. What happens when both sizes grow depends on the network. For a product of random matrices the order of the two limits changes the answer: [[The depth and width limits of a product of large random matrices do not commute]]. For residual networks with the scaling of the diffusion limit, [[peluchetti2019infinitely]] say that the order and the relative speed of $L$ and $D$ could matter too, and leave the question open (Appendix C).

For residual networks whose blocks are divided by the depth, all sizes can grow together. [[chaintron2026infinite]] study blocks of $m$ neurons that act on a hidden state of dimension $D$. Over a fixed number of training steps, and as $L$ and $D$ grow, the limit is the same along every path on which $D$ becomes small against the total number of neurons $Lm$. The limit is a [[Gaussian mean ODE]]: the velocity of the hidden state is an average over neurons, and training is gradient descent on this model.

![[A deep and wide residual network trained for a fixed number of steps follows gradient descent on a Gaussian mean ODE]]

> [!notation]
> - $T$ — the terminal time of the flow and of the diffusion; in the theorem above it is the number of gradient descent steps instead.
> - $D$ — the dimension of the state of the network.
> - $h$ — the state of the network or of its flow, with the layer or the time as an index.
> - $u$ — the state of the diffusion limit, $u_t$ at time $t$; in the [[Gaussian mean ODE]] it is the input weight vector of a random neuron.

The bound says how each size enters. The block width needs no lower bound of its own, because a deep network averages over the neurons of many blocks ([[Averaging over depth brings a trained residual network close to its mean ODE at any block width]]).

The theorem leaves three things open. The number of steps is fixed before the sizes grow, and the constants may grow exponentially with it, so nothing follows about training until convergence. Attention, layer normalization and the ReLU are outside it. And the paper leaves the scaling of the diffusion limit to future work. If the hidden dimension is proportional to $Lm$, it expects a limit without so simple a description (Section 5).

What a network in such a limit learns in its first steps is a further question. [[narovlansky2026early]] calculate it for blocks of one weight matrix, without error bounds. After two steps the output is still that of training with the initial tangent kernel ([[After two gradient steps a wide and deep residual network has the output of training with its initial neural tangent kernel]]). If the number of examples and then the input dimension $d$ are sent to infinity afterwards, the network learns in few steps at most a linear function of the input, up to powers of $1/d$ ([[At large input dimension a wide and deep residual network learns only a linear function early in training]]). The authors conclude that a limit which takes the width and the depth to infinity first may be too simple a model when the input dimension is large.

## Relation to other ideas

The framework is the depth counterpart of the [[Infinite-width limits]], and the two share the question of what a network becomes when one of its sizes goes to infinity. The block the limits are taken on is the [[Residual connection]], and the empirical story of why it makes deep networks trainable is on [[Residual connections]]; this page takes the same block to its continuum limit. The [[Deep linear network]] is the exactly solvable model in which depth enters through the product of the layers rather than through a flow, and its depth results — the learning time that stays finite as the depth grows, the initialization schemes that keep it finite — are the linear counterpart of what the flow limits say. The training-side counterpart of the flow limit is the [[Stochastic differential equation approximations of SGD]] framework, which takes a different limit of the same training dynamics. The page [[Neural ODEs|Neural ordinary differential equations]] collects the model family itself; this page is the framework that explains what its layers are the discretization of.

## Research on this topic

- [[An Euler-residual network converges to the flow of its vector field as the depth grows]] — this wiki's derivation of the convergence of the layers of an Euler-residual network to the flow of its vector field, from the correspondence [[chen2018neuronal]] state as the definition of their model.
- [[A trained residual network at fixed width converges to its continuum training dynamics with mean-square error of order one over the depth]] — [[feng2026law]]'s quantitative law of large numbers for the trained network: the trained forward states converge in mean square to a self-consistent continuum training dynamics, uniformly over layers, inputs and a fixed training-time interval, with error of order one over the depth.
- [[The trained residual network at fixed width has Gaussian fluctuations of order one over the square root of the depth in training time and depth]] — [[feng2026law]]'s functional central limit theorem for the trained network: the fluctuations at the scale of the inverse square root of the depth converge jointly in training time and depth to a centered Gaussian field solving a coupled linear forward–adjoint–parameter system.
- [[A deep and wide residual network trained for a fixed number of steps follows gradient descent on a Gaussian mean ODE]] — [[chaintron2026infinite]]'s theorem for the trained network when the depth, the block width and the hidden dimension grow together, over a fixed number of gradient steps, with an explicit error bound.
- [[After two gradient steps a wide and deep residual network has the output of training with its initial neural tangent kernel]] — [[narovlansky2026early]]'s calculation of the first two gradient steps of a wide and deep residual network, without error bounds.
- [[At large input dimension a wide and deep residual network learns only a linear function early in training]] — the same authors' calculation of what such a network learns early in training when the input dimension is large, without error bounds.