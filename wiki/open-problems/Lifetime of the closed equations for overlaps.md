---
type: open-problem
summary: "For how many steps does the closed equation for a few overlaps describe online SGD in high dimension, and which description takes over after that?"
home: "[[Open problems]]"
prerequisites: ["[[Effective dynamics of summary statistics]]", "[[Information exponent]]", "[[Online learning dynamics in teacher-student models]]"]
models: ["[[Multi-index models]]", "[[Tensor PCA]]"]
status: open
review: draft
---

> [!open]
> For a target, a law of the inputs and a random start, up to which number of steps, as a function of the input dimension, does the closed equation for the overlaps follow a run of online SGD with an error that vanishes, and which equation describes the run after that?

The limit theorems for the [[Effective dynamics of summary statistics|effective dynamics]] of training compare a run with an ordinary differential equation over a number of steps in proportion to the input dimension $d$. Learning from a random start often needs more. The weights then have an overlap of order $1/\sqrt d$ with the directions that matter, the equation starts at a point where it does not move, and the run leaves this point later than any fixed multiple of $d$ steps. So the theorems stop before the event that one wants to describe.

## The question

Let $G_k$ be the matrix of the inner products of the trained and the fixed weight vectors after $k$ steps of online SGD with the learning rate $\eta=c_\eta/d$. Let $F$ be the velocity of their closed equation. There are two solutions to compare with: $\bar G_t$ starts from the limit of the overlaps of a random start, and $\hat G_t$ from the overlaps of the weights with which the run did start. The **lifetime** of a solution is the longest time $\tau_d$ such that the largest distance between the run and the solution up to this time tends to zero in probability.

- **How long?** Find the lifetime of $\hat G_t$ as a function of $d$ for a class of targets and input laws.
- **What comes after?** Find a description of the run at later times with few numbers, some of them random, and an error that vanishes for as long as one trains.

> [!notation]
> - $G_k$ — the matrix of the overlaps after $k$ steps.
> - $\bar G_t$, $\hat G_t$ — the solutions of the closed equation from the limit of a random start and from the start of the run.
> - $F$ — the velocity of the overlaps in the closed equation.
> - $\tau_d$ — the lifetime of a solution.
> - $\mu$ — the growth rate of a small overlap at the point without overlap.
> - $\kappa$ — the information exponent of the target.
> - $c$ — a constant in the learning rate.

No paper states a conjecture that covers both parts for a class of targets. The nearest is a sentence of [[benarous2022highdimensional]] on a planted matrix: by putting together the diffusions of the overlap on many scales, one should be able to follow SGD to its stable point in $O(d\log d)$ steps "with precise asymptotics" (Section 3.3).

## What is known

### A lower bound on the lifetime for two-layer networks with Lipschitz equations

The error grows at most exponentially. As it starts at order $d^{-1/2}$, the lifetime is at least a small constant times $\log d$, which is a small constant times $d\log d$ steps.

![[SGD on a two-layer network stays near its limit equations up to an error that grows exponentially with time]]

### What happens at the random start

On the scale $1/\sqrt d$ the overlap follows a linear equation with noise. The noise is as large as the overlap itself.

![[From a random start the overlap with a planted matrix follows a linear diffusion that turns unstable at a critical signal]]

[[rangriz2026limit]] derives this diffusion for single-index models and shows that at an information exponent of two the start can attract or repel, by the activation, the learning rate and the noise (Theorem 3.5, Remark 3.7).

### The case of online PCA

For online PCA with one strong direction the law of the overlap from a random start is proved at each single time around the escape. It is the law of one curve that is shifted by a random time.

![[Online PCA from a random start finds the leading direction at a sharp multiple of d log d samples, with a random overlap in a window around it]]

The theorem speaks of one number of steps at a time, and not of the path of a run.

### How long learning takes

For one direction the information exponent $\kappa$ sets the time.

![[Online SGD recovers a rank-one parameter at a sample size set by the information exponent]]

So for $\kappa=2$ the number of steps is at least of the order $d\log d$, where the lower bound on the lifetime ends, and a little more than $d(\log d)^2$ steps are enough. For $\kappa\ge3$ and a learning rate that is small enough the number of steps is of the order $d^{\kappa-1}$ up to logarithms. For several planted directions of a tensor, [[benarous2024stochastic]] proves that directions are found one after another in an order that the start and the signal strengths set, with bounds on the number of samples (Theorems 1.5, 1.8 and 1.9). For odd order these are only directions with which some weight vector has a positive overlap at the start. For wide sums of even functions there are sharp times for all directions, at a learning rate much smaller than $1/d$, at which the noise of single examples does not matter: [[Online SGD learns the directions of a wide sum of even functions one by one at sharp times set by their weights]].

### Original work of this wiki

For Gaussian inputs and smooth losses, both parts of the question have an answer when the point without overlap is linearly unstable. For one direction this needs $\kappa=2$, an activation whose mean curvature has the right sign, and a learning rate at which the noise of single examples does not win. [[Online SGD from a random start learns along a fixed curve after a random delay if the leading growth rate is simple]] says that $\hat G_t$ has the lifetime $\frac{\log d}{2\mu}$, up to any smaller multiple of $\log d$, where $\mu$ is the growth rate at that point. After it the run follows a curve that a random amplitude selects, up to any polynomial number of steps. If only one deviation grows at the rate $\mu$, this is one curve or its counterpart on the other side, with a random delay. For the planted matrix the law of the delay is explicit, which confirms what [[benarous2022highdimensional]] expects: [[Online SGD finds a planted matrix along a logistic curve after a random delay with an explicit law]]. No person has checked these proofs.

For $\kappa\ge3$ and the correlation loss the closed equation of one direction has its lifetime at the order $d^{\kappa-1}$ if the learning rate is $c\,d^{-\kappa/2}$. Then the description that takes over is a diffusion that goes to infinity in finite time: [[The time at which a few neurons find a hidden direction of information exponent three or more stays random in high dimension]]. The delay is not a function of the start alone, because the noise of the steps contributes at the same order. It stops to matter at smaller learning rates, but only for neurons that start on the right side. With a width that grows like a power of $d$ the fastest neuron finds the direction after a number of steps that is sharp to leading order: [[No learning rate schedule lets a wide network find a hidden direction in fewer fresh examples than a sharp count]] and [[A learning rate that falls and then rises finds a hidden direction in the least possible number of fresh examples]]. No person has checked these proofs either.

### What depends on more than the closed equation

The closed equation is the same for many input laws, but the fluctuations at the start are not: [[Fluctuations of online SGD around an uninformative point depend on the third moment of the inputs]]. For inputs that are not Gaussian the overlaps can be compared with Gaussian ones up to a small multiple of $d\log d$ steps ([[Projections of non-Gaussian inputs stay close to Gaussian ones along online SGD up to order d log d steps]]), which ends before the escape.

## What a solution would have to show

- **Higher information exponents.** For $\kappa\ge3$ the drift of a small overlap is of the order of its power $\kappa-1$. At a learning rate of order $1/d$ the noise wins against it. If the point without overlap is then linearly stable, a run stays near it for longer than any power of $d$. For one direction, the correlation loss and learning rates of the order $d^{-\kappa/2}$ or smaller, the learning time has a known law (see the original work above). A solution would treat the squared loss, where a neuron also reacts to its own output and to the other neurons, and learning rates between $d^{-\kappa/2}$ and $1/d$.
- **Several rest points.** A network that learns one direction after another passes near several unstable points. The way in which it leaves the first sets where it comes near the second. A solution would give the joint law of the learning times. For diffusions with small noise there is such a theorem, on the time scale of the logarithm of the noise ([[bakhtin2011noisy]], Theorem 5.1). [[Escape from successive saddles]] asks a related question for deep linear networks: when does the start reverse the order of two modes?
- **Inputs that are not Gaussian.** For sign-symmetric inputs and spread-out weights the known bound on the error of the closed equation is of order $d^{-1/2}$ ([[Online SGD on sign-symmetric inputs with dependent coordinates keeps its overlaps near the solution of a closed equation]]). This is as large as the overlap at the start, so the bound does not decide the law of the delay. A solution would say which moments of the inputs change the law of the delay, and whether the curve after the escape stays the same.
- **Reused examples.** With a fixed training set the overlaps do not close by themselves, and the limit theorems hold for a fixed number of passes. For the $\log d$ passes that an escape from a random start needs there are bounds on the time and no law of it. [[chen2019gradient]] proves that full-batch gradient descent solves phase retrieval in $O(\log d)$ steps, with samples in proportion to $d$ times a power of $\log d$ (Theorem 1). [[kovacevic2026fullbatch]] does so for a truncated square with samples in proportion to $d$, from a very small start (Theorem 4.1). [[chen2026nonasymptotic]] follows noisy gradient descent on one fixed planted matrix through its escape and for a polynomial number of steps after it, with a bound on the time of the escape (Theorem 1.1). [[montanari2026phase]] makes a hypothesis on longer times for full-batch gradient descent on networks (Section 1). A solution would give the law of the delay, in which a fixed data set takes the place of the noise of the steps.
- **Growing numbers of overlaps.** With a width or a number of directions that grows with $d$, the smallest growth rates go to zero or the number of random delays grows.

An experiment settles little by showing that a run and the equation look alike, because an average over runs hides the delays. It has to compare the law of the learning times over many runs, or single runs after a shift in time.

## Approaches tried

- **Bounds on one overlap.** [[benarous2021online]] compares the overlap with a sequence that bounds it from below and shows that it escapes. This gives the order of the time up to logarithms for every information exponent, and not the law. With a small enough learning rate it also gives the path after the escape (Theorem 3.2).
- **The length of a plateau.** [[biehl1996transient]] linearizes the closed equations of two-layer networks at the point where they stop. The length of the plateau is the logarithm of the inverse deviation at the start over the growth rate, so it grows with half the logarithm of $d$ and differs between starts. The noise of the steps is left out, and there is no bound on the error.
- **Averages over the start.** [[arnaboldi2023escaping]] solves the closed equation from the random overlap and averages the learning time. It compares with simulations and finds the noise of the steps to matter little for the average. It has no bound on the error.
- **Diffusions near the start.** [[tan2023online]] and [[li2017diffusion]] describe the escape by a linear equation with noise as a heuristic, for phase retrieval and for the leading principal component. The proof of the first goes another way, and the second leaves out the random start.
- **Results on processes with small noise.** The theory of the escape from an unstable point is old in probability ([[turner2007convergence]], [[bakhtin2008exit]], [[barbour2015escape]], [[baker2018persistence]]). The [[A process with small steps leaves an unstable point along a curve that a random amplitude selects|general statement]] behind the original work above is of this kind. It needs a rest point with a positive growth rate, which is why it stops at $\kappa=2$. For $\kappa\ge3$ the point has no positive growth rate, and the noise carries the overlap until the drift takes over.
