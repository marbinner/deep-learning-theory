---
type: hub
aliases: [Optimization in deep learning]
summary: Why does gradient-based training reach low loss on a non-convex objective, and what makes a network trainable at all?
symbol: '\nabla\mathcal{L}'
---

Training minimizes a non-convex loss in millions of dimensions with a first-order method, and it works. This hub covers the shape of the loss landscape, the settings in which convergence can be guaranteed, how signals propagate through very deep networks, and what the choice of optimizer changes. Where the trajectory leads once training does work is the subject of [[Training dynamics]].

## Loss landscape

- [[Loss landscape]] — the geometry of the training objective as a function of the weights.
- [[Critical points and saddle points]] — in high dimension most critical points are saddles, and gradient methods escape them.
- [[Spurious local minima]] — when bad local minima provably exist and when they provably do not.
- [[Spin-glass models of loss landscapes]] — random-function models from statistical physics used to count and rank critical points.
- [[Hessian spectrum]] — the curvature of the loss has a bulk of eigenvalues near zero and a few large outliers.
- [[Sharpness]] — measures of curvature at a solution, chiefly the largest eigenvalue of the Hessian.
- [[Symmetries of the loss landscape]] — permutation and rescaling symmetries, and the degenerate directions they create.
- [[Mode connectivity]] — independently trained solutions are joined by simple paths of low loss.
- [[Linear mode connectivity]] — solutions joined by a straight line of low loss, after early training or after permuting units.
- [[Jamming transition in neural networks]] — the point where a network first fits all of its data, viewed as a constraint-satisfaction transition.
- [[Linear stability of minima under SGD]] — which minima SGD can stay in, given its learning rate, its batch size and the curvature there.
- [[Saddle points in high dimensions]] — why critical points of high-dimensional losses are mostly saddles.
- [[Permutation symmetry and model merging]] — aligning the hidden units of two networks so that they can be averaged.
- [[Ill-conditioning and preconditioning]] — how the spread of curvature across directions limits gradient descent, and what normalization, preconditioning and adaptive methods change about it.
- [[Gauss-Newton and Fisher matrices]] — the two positive semidefinite stand-ins for the Hessian of a network: when they coincide, and what each leaves out.

## Convergence guarantees

- [[Global convergence in the kernel regime]] — gradient descent on a sufficiently wide network reaches zero training loss at a linear rate.
- [[Polyak-Lojasiewicz condition]] — a condition weaker than convexity that overparameterized models satisfy and that still gives linear convergence.
- [[Global convergence in the mean-field regime]] — convergence of infinitely wide two-layer networks, viewed as a gradient flow over distributions of neurons.
- [[Benign landscapes in matrix factorization]] — non-convex factorization problems in which every local minimum is global.
- [[Convergence of Adam]] — what is proved about the convergence of Adam and when it fails.
- [[Convergence of SGD on nonconvex objectives]] — the rates at which stochastic gradient descent finds a point of small gradient, and the assumptions on smoothness and noise behind them.
- [[Lower bounds for nonconvex optimization]] — the number of gradient evaluations that any first-order method needs to find an approximately stationary point.
- [[Convergence of SGD under interpolation]] — when the model fits every sample the gradient noise vanishes at the optimum, and a constant step size converges at the rate of full gradient descent.
- [[Generalized smoothness]] — objectives whose curvature is bounded by the size of the gradient, the condition under which clipping and adaptive methods are analysed.
- [[SGD without replacement]] — why passing through the data in shuffled epochs converges faster than sampling with replacement.
- [[Nonsmooth optimization of ReLU networks]] — what a gradient is at the kinks of a ReLU network, what automatic differentiation returns there, and which convergence guarantees hold without smoothness.
- [[Implicit acceleration by overparameterization]] — replacing a linear layer by a product of layers changes the path of gradient descent and can shorten it, with no gain in expressivity.

## Trainability and signal propagation

- [[Vanishing and exploding gradients]] — gradients shrink or blow up exponentially with depth unless the network is conditioned to prevent it.
- [[Initialization schemes]] — choosing weight variances so that signals keep their scale from layer to layer.
- [[Signal propagation at initialization]] — a mean-field theory of how activations and gradients evolve through a random deep network.
- [[Edge of chaos]] — the boundary between ordered and chaotic signal propagation, where information travels deepest.
- [[Dynamical isometry]] — initializations whose input-output Jacobian has all singular values close to one.
- [[Normalization layers]] — what batch and layer normalization do to conditioning, scale invariance and trainable depth.
- [[Residual connections]] — why skip connections make very deep networks trainable.
- [[Pruning at initialization]] — removing weights before training, and what decides which subnetworks train.
- [[Quantization of neural networks]] — weights and activations stored in few bits, and the theory of the error it causes.

## Optimizers

- [[Gradient descent]] — the basic iteration, its stability threshold and its convergence on smooth objectives.
- [[Stochastic gradient descent]] — gradient descent with gradients estimated on minibatches.
- [[Momentum]] — heavy-ball and Nesterov acceleration, and what momentum does and does not buy in deep learning.
- [[Adaptive gradient methods]] — Adam and its relatives: per-coordinate step sizes, sign-descent behaviour, and why they dominate for transformers.
- [[Learning rate schedules and warmup]] — why starting with small steps and decaying them later helps.
- [[Weight decay]] — with normalization and adaptive methods it acts on the effective learning rate more than as a norm penalty.
- [[Gradient clipping]] — why clipping helps when the smoothness of the loss varies along the trajectory.
- [[Second-order and natural gradient methods]] — curvature-aware updates and their practical approximations.
- [[Mirror descent]] — gradient descent in the geometry of a potential, and the implicit bias that this geometry gives.
- [[Convergence of adaptive methods]] — when Adam, RMSProp and AdaGrad provably converge, and the counterexamples in which they do not.
- [[Sign descent]] — updating by the sign of the gradient, a simplified model of Adam.
- [[Min-max optimization]] — gradient methods on saddle-point objectives such as those of GANs, where cycling and divergence can replace convergence.
- [[Steepest descent under a norm]] — optimizers as steepest descent in a chosen norm, which gives sign descent, Shampoo and Muon.
- [[Learning-rate-free methods]] — optimizers that set their own step size from estimates of the distance to the solution.
- [[Local SGD and federated averaging]] — workers that take several local steps between averaging, and what is known of its convergence.
- [[Low-precision training]] — training in reduced numerical precision and what it does to optimization.
- [[Second-order optimization in deep learning]] — curvature-based methods and what limits them at scale.
- [[Critical batch size]] — the batch size beyond which larger batches stop reducing the number of steps.
- [[Adam versus SGD on transformers]] — adaptive methods train language transformers where plain stochastic gradient descent makes slow progress, and the explanations offered for the gap.
- [[Variance reduction in deep learning]] — why methods that provably speed up finite-sum optimization bring little in the training of deep networks.
- [[Learning without backpropagation]] — feedback alignment, forward gradients and local rules: what each computes in place of the gradient and how it scales with the size of the network.
- [[Zeroth-order optimization]] — training from values of the loss alone, without backpropagation, and how the cost grows with the number of parameters.
- [[Bilevel optimization]] — optimizing through the solution of another optimization problem, as hyperparameter tuning and meta-learning do, and how the outer gradient is computed or approximated.
