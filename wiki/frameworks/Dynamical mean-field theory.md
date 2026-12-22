---
type: framework
summary: "A statistical-physics method that replaces the training of a high-dimensional model by a self-consistent stochastic process for a single unit, with the kernels that describe the model as averages over that process."
aliases: [DMFT]
home: "[[Frameworks]]"
prerequisites: ["[[Neural tangent kernel]]", "[[Gaussian process]]"]
frameworks: ["[[Statistical mechanics of learning]]"]
review: draft
---

> [!claim]
> Dynamical mean-field theory replaces the training of a high-dimensional model by a self-consistent stochastic process for a single unit: the kernels that describe the model are averages over that process, and the process is driven by those same kernels, so the two have to be solved together.

**Dynamical mean-field theory** (DMFT) is a method of statistical physics for the trajectory of a disordered high-dimensional system. It applies to a model whose many units are exchangeable and whose parameters are random at initialization: instead of following every unit, it follows one, driven by a Gaussian noise whose covariance and response are fixed by the averaged behaviour of all the others. In deep learning it is applied in two ways. For a network of infinite width at a fixed feature-learning strength, the units are the neurons of a layer, and the kernels that summarize the network are the averages over one neuron ([[bordelon2022self]], Section 3). For a single-layer network on data of growing dimension, the object that replaces the whole weight vector is its projection on the noise of a typical pattern of the data ([[mignacco2020dynamical]], Section 4). Both give a typical-case description of the whole trajectory rather than a bound: the loss, the kernels and the generalization error are read off the process at every time, and the kernels concentrate over random initializations as the large parameter grows ([[bordelon2022self]], Section 3; [[mignacco2020dynamical]], Section 4). The derivation is a saddle-point argument on a path integral, and both sources call it heuristic ([[bordelon2022self]], Section 7; [[mignacco2020dynamical]], Section 1). For the second use there are now theorems: when a fixed number of weight vectors is trained on data of growing dimension, the equations are proved for several algorithms, over a fixed number of steps or of passes over the data.

## The idea

### The state is a kernel, not a parameter vector

A wide network has too many parameters to follow, but it is not unstructured. Its units are exchangeable, so the function it computes depends on the parameters only through averages over the units. The first of these averages is the feature kernel of a layer: the average inner product of the activations of two training examples at two times. The second is the gradient kernel: the same average for the signals that backpropagation carries into the layer ([[bordelon2022self]], Section 2).

![[Feature and gradient kernels]]

The pair is enough to write the evolution of the predictions: the neural tangent kernel at time $t$ is the sum of their products over the layers, so a trajectory of the kernels is a trajectory of the network. What the kernels do at infinite width is the question the theory answers, and the answer is that they concentrate but move. At the lazy end they do not move at all, and the network is the kernel of its initialization; the scale that decides how far they move is the feature-learning strength ([[bordelon2022self]], Section 5.2).

### The reduction: one neuron, driven by the kernels

The theory is applied in the limit in which the width $m$ and the scale $\gamma$ of the learning rate grow together, with $\gamma_0=\gamma/\sqrt{m}$, the feature-learning strength, held fixed. In that limit each neuron's pre-activation and pre-gradient are draws from one distribution, and the kernels are the averages of functions of those draws ([[bordelon2022self]], Section 3).

![[The kernels of a wide network obey self-consistent saddle-point equations]]

The equations are a fixed point. Given the kernels, the distribution of one neuron is determined: its pre-activation is a Gaussian process whose covariance is the feature kernel of the layer below, plus an integral over the past that carries the gradient kernel of the layer above and the derivative of the loss. Given the distribution, the kernels are its averages. Neither half can be computed without the other, and the source solves the pair by alternating: sample the process with the current kernels, recompute the kernels from the samples, and repeat ([[bordelon2022self]], Section 4; Appendix B).

> [!intuition] Why the two directions close
> The first integral in the equation for the pre-activation is what the neuron's own past does to it, carried by the response kernel; the second is what the loss does to it, carried by the feature kernel of the layer below and the derivative of the loss. Both are averages over the same population, so the neuron's law of motion is a statement about the population, and the population's averages are statements about the neuron.

### The same construction with the dimension as the large parameter

Its other use in this wiki is a single-layer network on a Gaussian mixture, where the large parameter is the dimension of the input rather than the width, and the whole trajectory reduces to one scalar ([[mignacco2020dynamical]], Section 4).

![[The trajectory of stochastic gradient flow on a Gaussian mixture is a self-consistent single-site process]]

There the single scalar is the projection of the weights on the noise of a typical pattern of the data. It follows a stochastic differential equation whose drift contains the magnetization and a response kernel, and whose noise has a covariance kernel; those kernels are averages over the same process of the first and second derivatives of the loss. The construction is the same as for the deep network: a large parameter, a saddle point, and a process for one site instead of many ([[mignacco2020dynamical]], Section 4).

### What is proved when the dimension grows

The equations have a proof when the network has a fixed number of weight vectors and the number of examples grows in proportion to the dimension. The physical derivation isolates one variable and asks how the rest of the system responds to it ([[dandi2026rigorous]], Section 1). This [[Cavity method]] argument can be turned into a proof that covers a whole class of first-order methods.

![[Dynamical mean-field equations hold for Lipschitz first-order methods on independent sub-Gaussian data]]

The theorem covers a fixed number of steps on the full sample. For SGD with small batches the number of steps grows, and the right clock is the number of passes over the data. A single example is then drawn at random times, which form a Poisson process.

![[Multi-pass SGD with small batches converges to a mean-field process driven by a Poisson clock]]

Two further theorems say how accurate the equations are and how long they last, for one weight vector on Gaussian data whose labels do not depend on the inputs. After a fixed number of steps the error is of order $1/\sqrt n$, also for losses that are not convex ([[Gradient descent on non-convex losses follows its mean-field equations up to one over the root of the sample size]]). And if the run has entered a region where the training objective is strongly convex, and moves slowly enough there, the equations describe all later times, including the minimum that is reached ([[Once gradient descent enters a strongly convex region its mean-field equations describe all later times]]). [[Effective dynamics of summary statistics]] sets these results next to those for fresh examples, where the memory disappears and the equations become ordinary differential equations.

## A worked example

The case in which the equations can be solved by hand is a deep linear network. With a linear activation the single-neuron fields are linear functionals of the Gaussian processes that drive them, so their covariances can be eliminated and the saddle-point equations become algebraic equations for the kernels of each layer ([[bordelon2022self]], Section 4.1).

![[The saddle-point equations of a deep linear network close in closed form]]

Two limits of the same equations show what the feature-learning strength does. At zero it gives the static neural tangent kernel: the kernels of every layer stay at their initial values, and the network is a kernel method. As it grows, the kernels move, and for whitened inputs and a two-layer network the error of the predictor follows an ordinary differential equation that starts as exponential decay and turns into a logistic curve ([[bordelon2022self]], Section 4.1; Appendix F.1.1). The source reports that the change of a layer's kernel over training grows with the depth of the network at the same feature-learning strength (Section 4.1, Figure 2), which is what a perturbative calculation in the inverse width also gives (Section 5.2).

## What it has explained

### The trajectory of a trained network

The theory's claim is not only that a limit exists but that its solution describes networks of the widths that are trained. [[bordelon2022self]] compares the predicted kernels with the kernels computed from the hidden activations of a depth-four tanh network of width up to 2500, trained on a subsample of CIFAR-10, and reports that the loss curve, the distribution of the pre-activations and the kernels of each layer agree, with the agreement improving as the width grows.

![[Dynamical mean-field theory predicts the kernel dynamics of finite-width networks]]

The comparison is with the whole kernel over pairs of examples and pairs of times, not only with the final prediction, so what is checked is the trajectory of the features and not just the loss ([[bordelon2022self]], Figure 1). The same source reports that the loss and kernel dynamics of a depth-five convolutional network on two classes of CIFAR are nearly unchanged when the number of channels is doubled and the feature-learning strength is held fixed (Section 6, Figure 5).

### Which features a reused sample can teach

When the same sample is used at every step, the equations show what the labels can still teach. For a [[Multi-index models|multi-index target]] they prove that after any fixed number of full-batch steps the weights are uncorrelated with a certain set of hard directions, however large the ratio of examples to dimensions is ([[Gradient descent on a reused sample stays uncorrelated with the hard directions for any fixed number of steps]]). They also give the ratio above which the Hessian of the training loss has a negative direction along these hard features ([[The training Hessian gains a negative direction along a hard feature above a critical sample ratio]]).

### Feature learning as one parameter

The framework puts the lazy and the rich regime on one axis. At feature-learning strength zero the equations reduce to the static kernel, and as it grows the kernels move and the network learns features; the source shows that this single parameter interpolates between the two ends, and that the approximations built for the lazy end — the static kernel, the gradient independence ansatz, leading-order perturbation theory — fail as it grows while the self-consistent solution stays accurate ([[bordelon2022self]], Section 5, Figure 4).

### What the noise of the algorithm does

In the single-layer setting the process carries the batch fraction and the persistence time of the algorithm, so the effect of stochasticity can be read off the trajectory rather than argued. [[mignacco2020dynamical]] reports that a smaller batch lowers the generalization error at long times and shifts its early-stopping minimum to larger times, and that the training accuracy reaches one while the generalization error stays away from zero — the interpolating regime.

![[A smaller batch lowers the generalization error of stochastic gradient flow on a Gaussian mixture]]

The source also reports that regularization and a smaller batch have a similar effect on the learning curve in the same model, which is the kind of comparison the framework makes available ([[mignacco2020dynamical]], Section 5, Figure 1).

## Relation to other ideas

The framework is one of several infinite-size descriptions, and what distinguishes them is which size grows and what object has a limit. In the [[Mean-field limit]] the width grows and the output is scaled by its inverse, the neurons stay exchangeable, and the limit is a flow over the distribution of the neurons — a Wasserstein gradient flow of a convex functional. In the deep-network version of dynamical mean-field theory the width also grows, but the learning rate grows with it, so each neuron moves by an amount of order one while the network's state is summarized by kernels over pairs of examples and times rather than by a distribution over neurons. The source says its equations at unit feature-learning strength recover the stochastic process that the tensor programs analysis derives for the [[Maximal update parametrization]] ([[bordelon2022self]], Section 1.1; Appendix N.6).

The lazy end of the theory is the [[Neural tangent kernel]]: at feature-learning strength zero the fields are the Gaussian processes themselves and the kernels do not move ([[bordelon2022self]], Section 3.2). The [[Neural network Gaussian process]] is the same limit at initialization, before any training.

The single-layer version is close to [[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]], where the input dimension grows and the widths stay finite; there the trained object is a two-layer student in a [[Teacher-student setup]] and the order parameters are its overlaps with the teacher. There the data are labels from a teacher network; here they are a Gaussian mixture, and the generalization error of the process is one of its averages ([[mignacco2020dynamical]], Section 4).

The method comes from the statistical mechanics of disordered systems. Its static counterpart in this wiki is [[Statistical mechanics of learning]], the replica analysis of a single time, and [[High-dimensional asymptotics]] is the family of limits in which sizes grow in proportion ([[bordelon2022self]], Section 1.1; [[mignacco2020dynamical]], Section 1).

## Where it stops working

- **For deep networks the derivation is heuristic.** Both sources of the original derivations describe their derivation as a saddle-point argument that is not a proof; one says the DMFT "is in general a heuristic statistical physics method" that "has been amenable to rigorous proof in some cases" ([[mignacco2020dynamical]], Section 1), and the other says its technique "is not entirely rigorous and relies on heuristic physics techniques" ([[bordelon2022self]], Section 7). The theorems on this page are for a fixed number of weight vectors, with no training of deeper layers. This wiki records none for the kernels of a deep network of growing width.

- **The proofs stop at a fixed time.** They cover a fixed number of steps or of epochs, chosen before the dimension grows. Only the theorem on strongly convex regions goes further, and its condition concerns the run itself. A number of steps that grows with the dimension, even as slowly as its logarithm, is not covered: whether the equations then still predict when hard directions are found is a hypothesis ([[montanari2026phase]], Section 1).

- **The regime is narrow.** For the deep network the number of training points and the number of time steps stay of order one as the width grows, so the kernels are matrices of fixed size; the authors say the theory may break down outside that regime ([[bordelon2022self]], Section 7). For the single-layer network the dimension and the number of samples grow together with a fixed ratio ([[mignacco2020dynamical]], Section 2).

- **Solving it is expensive.** The deep-network equations are solved on matrices of size $nT \times nT$, at a cost of order $n^3T^3$ in the number of training points and time points, which is cheaper than a network of width $m$ only when $m$ is much larger than $nT$ ([[bordelon2022self]], Section 7, Table 1). The single-layer equations are solved by iterating a stochastic process, one scalar at a time ([[mignacco2020dynamical]], Appendix A.3).

> [!notation]
> - $T$ — in this cost, the number of time points on the grid on which the kernels are computed.

- **The evidence is a small experiment.** The comparison with trained networks is on ten training points of CIFAR-10 and on two classes of CIFAR, at widths up to 2500 ([[bordelon2022self]], Section 4, Figure 1; Section 6, Figure 5). The single-layer comparison is at dimensions 500, 1000, 5000 and 10000 on a Gaussian mixture ([[mignacco2020dynamical]], Section 5). Neither is evidence that the theory describes ImageNet-scale training, and neither source claims it.

- **The data are structured or have independent coordinates.** The theorems take inputs with independent coordinates, Gaussian in some of them. The single-layer derivation of [[mignacco2020dynamical]] is for a Gaussian mixture, and the authors say its extension to a hidden layer is left for future work ([[mignacco2020dynamical]], Section 2). The deep-network derivation places no condition on the data, but its solved examples are small subsamples and two classes of CIFAR.

- **A gap in the derivation.** The deep-network equations are written for a generic differentiable loss, and [[bordelon2022self]] does not state a condition on the loss beyond that (Section 3.2); the statement of [[The kernels of a wide network obey self-consistent saddle-point equations]] records no condition on the objective for that reason.
