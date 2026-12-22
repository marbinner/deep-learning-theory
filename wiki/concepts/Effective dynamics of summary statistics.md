---
type: concept
summary: "In high dimension a fixed number of overlaps and norms can follow a closed equation while a model trains, for a number of steps that each theorem states."
home: "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[Single-index models]]", "[[Online learning dynamics in teacher-student models]]"]
frameworks: ["[[High-dimensional asymptotics]]", "[[Dynamical mean-field theory]]"]
models: ["[[Tensor PCA]]", "[[Multi-index models]]", "[[Gaussian mixture classification]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> When a loss sees the input only through a few projections, a few overlaps and norms of the weights follow a closed equation as the dimension grows. Under SGD, momentum, Adam and Muon on fresh examples the equation holds for a number of steps proportional to the dimension. If examples are reused, what closes is a random process with a memory of its past.

The **effective dynamics** of a training algorithm is a closed equation for a few numbers that summarize the weights. The numbers are called **summary statistics**: for example the overlap of a weight vector with a hidden direction, and its norm. The weights themselves have millions of coordinates and move at random. If the few numbers close, the learning curve can be computed by solving a small system, with no simulation of the large one. One can then compare algorithms, find thresholds and say how many examples a phase of training takes. This page says what closes, for which algorithms, at which size of the learning rate and for how long. The last point matters most when theorems are compared, because nearly all of them stop at a number of steps that the dimension fixes.

The approach is older than its proofs. [[Online learning dynamics in teacher-student models]] tells how physicists derived such equations for two-layer networks on fresh Gaussian examples, and what the solutions look like. This page is about the general method and its limits.

## Intuition

**Why a few numbers can be enough.** Take a loss that depends on the input $x$ only through a few projections $w_i^\top x$ and $v_j^\top x$, on weight vectors $w_i$ and on fixed hidden directions $v_j$. If $x$ is Gaussian, the projections are jointly Gaussian, and their law is fixed by the inner products of these vectors. The mean change of an inner product in one step of SGD is a mean over this law. So it is a function of the inner products alone.

**Why the noise does not disappear.** Let the learning rate be $\eta = c_\eta/d$. One step moves the weights by $\eta$ times a gradient whose squared norm is of order $d$. The squared norm of the weights then grows by about $\eta^2 d = c_\eta^2/d$ from the noise alone. Over the $d/c_\eta$ steps that make up one unit of time this adds up to a change of order $c_\eta$, which is as large as the effect of the mean gradient. For an overlap with one fixed direction, the noise has random signs and averages out. The limit is therefore a deterministic equation with one extra term, and this term makes the norm grow and the alignment shrink. For a smaller learning rate the term vanishes and what remains is gradient flow on the population risk.

**Why time is counted in units of the dimension.** With $\eta$ of order $1/d$, a change of order one takes order $d$ steps. On fresh examples this is also order $d$ examples.

> [!notation]
> - $v_j$ — a fixed hidden direction on which the labels depend.
> - $c_\eta$ — the step-size constant: the limit of the learning rate times the input dimension.
> - $s$ — in the example with a hidden matrix, the overlap of the weights with the hidden direction.
> - $r$ — in that example, the squared norm of the part of the weights that is orthogonal to the hidden direction.

## The smallest model that shows it

At each step the algorithm reads a new noisy copy of a matrix $\beta v^\star v^{\star\top}$ with a hidden unit vector $v^\star$, and takes one step on the squared error of the rank-one fit $\theta\theta^\top$. Two numbers are enough: the overlap $s = \theta^\top v^\star$ and the squared norm $r$ of the rest of $\theta$. In the limit they follow two equations, and the statement below gives them for a tensor of any order $k$. The matrix is $k = 2$.

![[Online SGD on noisy copies of a planted tensor follows two equations with a critical signal strength]]

At $c_\eta = 1$ the point of zero overlap is stable for $\beta < 1$ and unstable for $\beta > 1$. The noise of SGD sets this threshold: with a smaller step-size constant the overlap grows for weaker signals. A random start has an overlap of order $1/\sqrt d$, which is zero in these equations. To see the first moments of learning, one multiplies the overlap by $\sqrt d$. It then follows a linear equation with noise, which returns to zero for $\beta < 1$ and grows for $\beta > 1$.

![[From a random start the overlap with a planted matrix follows a linear diffusion that turns unstable at a critical signal]]

The same two numbers describe momentum and Adam, with other coefficients. This gives an exact comparison of the three algorithms at one learning rate.

![[Adam keeps the direction of a planted matrix at learning rates where SGD and momentum lose it]]

## Formal statement

A family of statistics that has a limit equation of this kind is called [[Asymptotically closable summary statistics|asymptotically closable]]. The definition asks that the drift and the noise of the statistics become functions of the statistics alone, uniformly where they are bounded. For online SGD this is enough.

![[Closed summary statistics of online SGD converge to a stochastic differential equation]]

Algorithms with a memory need one more idea. The moving average of momentum or Adam forgets its past in a bounded number of steps, while the weights need order $d$ steps to move. At each moment the average is therefore in its stationary law at the current weights, and it can be averaged out.

![[Momentum, Adam and Muon drive closed summary statistics along an ordinary differential equation]]

The theorem is general and conditional. For losses of finitely many projections of Gaussian or Gaussian-mixture inputs its conditions are verified: [[SGD, momentum, Adam and Muon follow closed equations in the same inner products with different coefficients]].

The inputs need not be Gaussian, as long as their noise has independent coordinates and the weights do not concentrate on a few of them.

![[The closed equations of online SGD do not depend on the noise distribution for spread-out weights]]

**Reused examples.** When the same examples come back, the weights depend on them, and the overlaps no longer close by themselves. What closes is a random process for one typical weight and one typical training example, with a Gaussian noise and a memory. This is [[Dynamical mean-field theory]]. For small batches drawn again and again from one sample, the times at which an example returns form a Poisson process.

![[Multi-pass SGD with small batches converges to a mean-field process driven by a Poisson clock]]

## How long each result holds

Here $n$ is the number of examples and $B$ the batch size, and the results on reused examples take $n$ proportional to $d$. "Fixed" means that the number does not grow with the dimension.

| Data | Algorithm | Training time covered | What is described | Rate | Source |
| --- | --- | --- | --- | --- | --- |
| fresh | online SGD, two-layer networks | a fixed multiple of $d$ steps | overlaps, by an ordinary differential equation | $1/\sqrt d$ | [[goldt2020dynamics]] |
| fresh | online SGD, any closable statistics | a fixed multiple of $1/\eta$ steps: $O(d)$ at the critical learning rate | statistics, by a differential equation with or without noise | none | [[benarous2022highdimensional]] |
| fresh | momentum, Adam, Muon | a fixed multiple of $1/\eta$ steps: $O(d)$ at the critical learning rate | statistics, by an ordinary differential equation | none | [[jagannath2026highdimensional]] |
| fresh, not Gaussian | online SGD | $O(d)$ steps | the same equation as for Gaussian noise | none | [[gheissari2025universality]] |
| fresh, not Gaussian | online SGD | up to a small constant times $d \log d$ steps, while the weights stay bounded in this run and in one on Gaussian inputs | only that projections of a fresh input look Gaussian | none | [[gheissari2025universality]] |
| reused | SGD with batches of a smaller order than $n$ | a fixed number of epochs, that is $O(n/B)$ steps | laws of weights and training projections, by a process with memory | none | [[fan2026highdimensional]] |
| reused | any first-order method with Lipschitz functions | a fixed number of steps | laws of weights and predictions | none | [[dandi2026rigorous]] |
| reused | full-batch gradient descent on the first layer | a fixed number of steps; long times only after $d \to \infty$ | laws of weights, and outliers of the training Hessian | none | [[montanari2026phase]] |
| reused | gradient descent and SGD with batches of a fixed fraction of $n$, one weight vector, labels that do not depend on the inputs | a fixed number of steps | laws, correlations and responses | $1/\sqrt n$ | [[bosch2026frozen]] |
| reused | gradient descent, as in the row above | all times after a fixed step, if the run is then in a strongly convex region and slow enough | laws of the weights and the minimum that is reached | geometric in time | [[bosch2026frozen]] |

Three things can be read from the table.

- **Steps are not comparable across the two kinds of data.** One full-batch step uses all $n$ examples, and an epoch of small batches uses each of them about once. A fixed number of full-batch steps therefore costs order $d$ gradient evaluations of single examples, as many as order $d$ online steps.
- **A slow escape from a random start is not covered.** If the drift of an overlap vanishes when the overlap is zero, the limit equation stays there for ever. The algorithm does not: for a target of information exponent two, online SGD builds an overlap in order $d \log d$ steps. Theorems that follow one overlap directly, with bounds and not with a limit equation, do cover that time ([[Online SGD recovers a rank-one parameter at a sample size set by the information exponent]]). [[benarous2022highdimensional]] expects that the limit equations can be continued to it (Section 3.3), and [[montanari2026phase]] makes a similar hypothesis for full-batch gradient descent (Section 1). Neither proves it.
- **The limit of long time is taken after the limit of high dimension** in every statement about where training ends, except in the last row. Exchanging the two is what that row proves, under a condition on the run.

## Evidence and limits

The limit equations agree with simulations at the sizes the papers try. [[benarous2022highdimensional]] compares them with runs at dimensions from 250 to 2000, [[jagannath2026highdimensional]] at dimension 10000, and [[fan2026highdimensional]] on 8000 examples in dimension 10000. The agreement is for the models of the theorems, not for deep networks.

The equations fail, or are not known to hold, in these cases.

- **Weights that concentrate on a few coordinates.** With inputs that are not Gaussian, two starts with the same overlaps can have different limits: [[A start on a coordinate axis makes the limit of online SGD depend on the fourth moment of the inputs]]. Adam needs spread-out weights even for Gaussian inputs, because it rescales each coordinate.
- **The scale of a random start.** The fluctuations that decide how an overlap leaves zero are not universal: [[Fluctuations of online SGD around an uninformative point depend on the third moment of the inputs]].
- **Penalties that act on each coordinate.** With a separable penalty other than the squared norm, the limit of online SGD exists but is an equation for the law of a weight. The overlaps alone do not close ([[fan2026highdimensional]], Section 3.2).
- **Larger learning rates.** At a learning rate of larger order than the critical one, the terms that come from the noise need not have a limit, and the theorems do not apply ([[benarous2022highdimensional]], Section 2.1).
- **Many projections.** All theorems on this page keep the number of trained weight vectors and of hidden directions fixed while the dimension grows.
- **Non-smooth activations.** The general theorems on two-layer networks ask for smooth activations. The ReLU is covered in special cases only, such as the network of [[The chance that SGD finds the best exclusive-or classifier tends to one exponentially fast in the width]].

> [!open]
> For which targets and algorithms do the limit equations, or a corrected form of them, describe training for order $d \log d$ steps and longer from a random start? And for reused data, when can the number of steps grow with the dimension? No result on this page answers either question without an assumption on the run itself.

## Relation to other ideas

- **[[Dynamical mean-field theory]]** is the general form of the method for reused data. The equations for overlaps are the special case without memory, and the large-sample limit of the mean-field process gives them back ([[fan2026highdimensional]], Section 3.2).
- **[[Stochastic differential equation approximations of SGD]]** replace SGD by a diffusion in all $p$ parameters at a small learning rate and in a fixed dimension. Here the learning rate goes to zero with the dimension, and the noise survives in a different way. In linear regression the two descriptions give the same errors ([[SGD and its Gaussian diffusion approximation have the same limiting errors in linear regression]]). [[Lifetime of a diffusion approximation to SGD]] asks how long the other approximation holds.
- **[[Mean-field limit]]** lets the width go to infinity and follows a distribution of neurons. Here the width is fixed and the input dimension grows.
- **[[Information exponent]]** tells how long online SGD stays near zero overlap. In the language of this page, the drift of the overlap near zero is of the order of the overlap raised to the exponent minus one.
- **[[Gaussian equivalence]]** is the statement that inputs may be replaced by Gaussian ones. The universality of the limit equations is its dynamical form, and [[Projections of non-Gaussian inputs stay close to Gaussian ones along online SGD up to order d log d steps]] is the version for weights in training.
- **[[Data reuse in multi-index learning]]** asks what the second pass over the data adds. The comparison of the two halves of the table is one way to answer: [[Repeated passes give an overlap within a fraction of an epoch where fresh examples give none]].
- **[[Edge of stability]]** has a counterpart in these equations. [[The population risk of online algorithms falls only while an effective sharpness is below two over the step-size constant]].
