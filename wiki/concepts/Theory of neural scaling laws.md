---
type: concept
summary: "Solvable models that derive the exponents from the spectrum of the data and the structure of the task."
home: "[[Scale and emergence]]"
prerequisites: ["[[Linear regression]]", "[[Power-law scaling of the test loss]]"]
frameworks: ["[[Kernel methods]]", "[[High-dimensional asymptotics]]"]
models: ["[[Random features model]]"]
explains: ["[[Neural scaling laws]]"]
status: partial
review: draft
---

> [!claim]
> Three mechanisms set the exponents in models that can be solved. The concentration of the trained model's output gives an exponent of one. The resolution of a smooth data manifold gives an exponent proportional to one over the dimension of the manifold. And if a target has many parts that are learned one after another, the exponent follows from how fast their weights fall.

**Theory of neural scaling laws** is the body of results that derive the power laws of [[Neural scaling laws]] from the properties of the data and the model, instead of fitting them. The empirical regularity is that the test loss falls as a power law in the number of parameters and in the size of the training set ([[Power-law scaling of the test loss]]); the theory asks what sets the exponent. [[bahri2024explaining]] divide the behaviour into four regimes, two for each of the two sizes: a **variance-limited** regime, in which the loss approaches its limit with a correction of order one over the size grown, and a **resolution-limited** regime, in which one size is effectively infinite and the loss falls as a power law whose exponent is set by the data. The variance-limited exponent is one, derived from the concentration of the trained network's output together with a smooth loss. The resolution-limited exponent is data-dependent: it is the decay exponent of the spectrum of the kernel of the model, and for a smooth kernel on a $d$-dimensional manifold it is proportional to $1/d$. The two sizes are tied together in a linear model by an exact exchange of projections, which makes the dataset-scaling and parameter-scaling exponents equal. This theory leaves out feature learning: its derivations are exact for models that are linear in their features, which describes a network only in the large-width limit. A newer line of work derives power laws for two-layer networks that learn their features by SGD or a variant of it, on targets made of many orthogonal directions ([[ren2025emergence]], [[benarous2025learning]]).

## Intuition

The four regimes come from two questions: how fast does the loss approach its limit when one size grows, and how finely does the model resolve the data when the other size is effectively infinite?

The first question is about variance. If the output of the trained network concentrates around a limit as the dataset grows or the width grows, and the loss is a smooth function of the output, then the loss also approaches its limit, with a correction of the order of the variance of the output rather than of its standard deviation. The variance of the output falls as one over the number of training examples and as one over the width, so the loss approaches its limit at rate one over each of them. This is [[Variance-limited scaling]], and it gives an exponent of one without any fitting.

The second question is about resolution. When one size is effectively infinite, the remaining size decides how finely the model can resolve the data. If the data lie on a $d$-dimensional manifold, more data or more parameters let the model pin the target at more points, and the distance from a test point to the nearest pinned point falls as a power of the number of points. Since the model, the target and the loss are Lipschitz, the loss at a test point is bounded by a constant times that distance, and the loss falls as a power of the number of points with exponent one over the dimension of the manifold. This is [[Resolution-limited scaling]].

The two mechanisms meet where the two sizes become comparable: the power law holds only while the hierarchy between the sizes is maintained.

A third question is about the course of training: what has the model not learned yet? Suppose that the target is a sum of many parts, that part $k$ has the weight $k^{-\gamma}$, and that it is learned suddenly at a time proportional to $k^\gamma$. At time $t$ the parts up to rank $t^{1/\gamma}$ are learned. The risk is the sum of $k^{-2\gamma}$ over the others, which is of the order of $t^{-(2\gamma - 1)/\gamma}$ for $\gamma > 1/2$. Many sudden drops add up to a smooth power law.

## The smallest model that shows it

The smallest setting in which the exponents can be computed rather than fitted is the [[random features model (definition)]] with a teacher-student target, the model of [[bahri2024explaining]] (Section 2.3). The teacher is a linear combination of a larger pool of features, and the student is built out of a subset of the teacher's features. The teacher weights are drawn from a standard normal distribution and averaged over in the test loss. The student's $p$ features are formed by projecting the pool of teacher features onto a $p$-dimensional subspace, and the student's parameters are the coefficients of these $p$ features. The weights are initialized at zero and the model is trained to the minimum of the mean squared error on a training set of size $n$.

With these choices the test loss has a closed form. In the limit of infinite data, the test loss is

$$R(p) = \frac{1}{2N} \left[\operatorname{tr}\mathcal{C} - \operatorname{tr}\left(\mathcal{C}\mathcal{P}^{\top}\left(\mathcal{P}\mathcal{C}\mathcal{P}^{\top}\right)^{-1}\mathcal{P}\mathcal{C}\right)\right],$$

where $N$ is the number of features in the teacher's pool, $\mathcal{C}$ is the feature-feature second moment matrix of the pool and $\mathcal{P}$ the projector onto the student's features. In the limit of infinite parameters, the test loss is

$$R(n) = \frac{1}{2} \mathbb{E}_x\left[\mathcal{K}(x,x) - \vec{\mathcal{K}}(x)\bar{\mathcal{K}}^{-1}\vec{\mathcal{K}}(x)\right],$$

where $\mathcal{K}$ is the kernel of the teacher's features, $\vec{\mathcal{K}}$ restricts one of its arguments to the $n$ training points and $\bar{\mathcal{K}}$ restricts both. The first formula projects the target onto the features the model has; the second projects it onto the training points it has. Exchanging one projection for the other turns one formula into the other, which is the duality of [[bahri2024explaining]] (Section 2.4): growing the features and growing the data do the same thing to the loss.

> [!notation]
> - $N$ — the number of features in the teacher's pool.
> - $\mathcal{C}$ — the feature-feature second moment matrix of the teacher's pool, $\mathbb{E}_x[F(x)F(x)^{\top}]$.
> - $F(x)$ — the vector of the teacher's pool features at the input $x$.
> - $\mathcal{P}$ — the projector onto the $p$-dimensional subspace of the teacher's pool that the student's features span.
> - $\mathcal{K}$ — the kernel of the teacher's features, $\frac{1}{N}F(x)^{\top}F(x')$.
> - $\vec{\mathcal{K}}$ — the kernel with one argument restricted to the $n$ training points.
> - $\bar{\mathcal{K}}$ — the kernel with both arguments restricted to the $n$ training points.

The exponent comes from the spectrum. If the eigenvalues of the feature covariance decay as a power law, $\mu_i \asymp i^{-(1+\beta)}$, then the loss falls as $n^{-\beta}$ in the dataset size and as $p^{-\beta}$ in the number of features: the dataset-scaling exponent and the parameter-scaling exponent are both equal to the decay exponent of the spectrum. For a sufficiently smooth kernel on a $d$-dimensional manifold the spectrum is bounded above by the power $1 + t/d$, and in the generic case where it saturates this bound the exponent is proportional to $1/d$.

## Formal statement

The variance-limited regime is a theorem about the loss of any trained network whose output concentrates.

![[Variance-limited scaling follows from concentration of the network output]]

The resolution-limited regime is a pair of bounds, one for each size, for any model that interpolates data drawn from a smooth manifold.

![[Resolution-limited scaling with dataset size]]

![[Resolution-limited scaling with model size]]

In the linear random-feature model the loss follows a power law with the exponent of the kernel spectrum.

![[The kernel spectrum sets the resolution-limited exponent]]

The two dependences are tied together by an exact exchange in the linear model.

![[The underparameterized and overparameterized losses of a linear model are related by exchanging projections]]

The bound on the spectrum is what connects the exponent to the dimension of the data manifold.

![[A smooth kernel on a d-dimensional manifold has a spectrum bounded above the power 1 plus t over d]]

The remaining statement is about a network that learns its features. The parts of the target are directions of the input, and a two-layer network finds them by online SGD.

![[The risk of online SGD on a power-law sum of even functions falls as a power of the number of steps until the width stops it]]

[[Gradient flow on a quadratic network learns the directions of a wide teacher at times inverse to their weights|Quadratic networks]] follow the same power of time, for a student of fixed width. The same mechanism is proved for a linear classifier, where the parts are classes: [[The cross-entropy of softmax regression on power-law classes falls as a power of time until a time set by the noise]].

## Evidence and limits

[[bahri2024explaining]] test the theory in three settings. In the teacher-student setting, a teacher deep network generates synthetic data and a student network learns from it, so that the dimension of the data manifold can be tuned by scanning over the dimension of the inputs to the teacher. The interpolation exponents closely match the prediction $4/d$ (Section 3.1). On real datasets, the variance-limited exponent is one across a variety of datasets, architectures, batch sizes and losses, with deep fully-connected and convolutional networks with ReLU or Erf nonlinearities and mean squared error or cross-entropy losses (Section 3.2). The resolution-limited exponent varies with the data: adding Gaussian noise to the inputs of CIFAR-10 changes it, while changing the number of target classes by grouping the classes of CIFAR-100 into broader categories does not (Section 3.3). The authors read this as evidence that the network learns to model the input data manifold, independent of the classification task.

The theory has limits, which the authors state (Section 4.1, and Section 4 on feature learning).

- The results are asymptotic, while the experiments are run with finite models and datasets. The resolution-limited regime requires a hierarchy between the two sizes, and the predicted scaling breaks down as the hierarchy is lost.
- The resolution-limited analysis for deep networks relies on positing the existence of a data manifold, and a precise definition of the data manifold is lacking. The experiments use imperfect proxies, such as the nearest-neighbour distances in the final embedding layer of a trained network.
- The random-feature derivation applies exactly only in the large-width limit. The kernels of finite-depth and finite-width networks evolve during training, so feature learning lies outside the theory. The authors list deriving the effects of feature learning as a direction for future work.

The theorems on networks that learn features have limits of their own. The inputs are Gaussian without a preferred direction, the directions of the target are orthogonal, and the units apply the function that the target is made of. The power law of the weights is assumed and not found in data. [[ren2025emergence]] find a slope a little steeper than the predicted one in simulations with gradient descent on the exact risk (Section 2.4), and [[benarous2025learning]] find slopes for ReLU networks near those of the quadratic theory, over a range that was chosen by eye (Appendix A).

The measured relation between the exponent and the intrinsic dimension of standard datasets is described as less clear than in the teacher-student models: the teacher-student models follow the $4/d$ prediction, while the relationship for a convolutional network and a Wide ResNet on standard datasets is less so (Figure 1b).

## Relation to other ideas

- **[[Neural scaling laws]]** is the phenomenon this page explains: the empirical power laws whose exponents the theory derives.
- **[[Double descent]]** is connected to the duality of the linear model. The source notes that sample-wise double descent is a concrete realization of the exchange of projections for a simple data distribution.
- **[[Lazy and rich regimes]]** and **[[Limitations of the kernel regime]]** mark what the theory leaves out. The derivations of [[bahri2024explaining]] are exact for models that are linear in their features; a network whose features change during training is outside them (Section 4). The theorems on two-layer networks trained by SGD are a first step beyond this limit.
- **[[Overparameterization]]** is the regime in which the resolution-limited bounds are stated: the model has more parameters than training examples, and the dataset size is what limits the loss.
- **[[Kernel regression learning curves]]** connects the exact linear results to covariance spectra, for test error as a function of sample size in kernel models.
- **[[Statistical mechanics of learning]]** is the framework behind the replica calculation of the source, which derives the resolution-limited exponents without the large-exponent approximation.
