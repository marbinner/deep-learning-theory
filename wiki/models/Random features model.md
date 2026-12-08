---
type: model
aliases: [Random features regression, Random feature model, Random features]
summary: A two-layer network whose first layer is random and frozen, so that only the linear readout is trained.
home: "[[Model systems]]"
prerequisites: ["[[Linear regression]]", "[[Kernel methods]]"]
frameworks: ["[[Random matrix theory]]", "[[High-dimensional asymptotics]]"]
explains: ["[[Double descent]]"]
review: draft
---

> [!claim]
> Freeze the first layer of a two-layer network at its random initialization and train only the output weights. What remains is linear regression on random non-linear features: simple enough to solve exactly, yet with separate controls for the number of parameters, the number of samples and the input dimension.

The **random features model** is the simplest neural network that can be analysed completely. Because its features never change, it is also the reference point for everything that depends on features being learned.

## Definition

> [!definition] Random features model
> Draw weights $w_1, \dots, w_N \in \mathbb{R}^d$ independently from a fixed distribution and do not train them. The model is
> $$f(x; a) = \frac{1}{\sqrt{N}} \sum_{j=1}^{N} a_j \, \varphi(w_j^\top x),$$
> with activation $\varphi$ and trainable coefficients $a \in \mathbb{R}^N$. The coefficients are fitted by ridge regression,
> $$\hat a = \arg\min_a \; \frac{1}{n} \sum_{i=1}^{n} \bigl(y_i - f(x_i; a)\bigr)^2 + \lambda \lVert a \rVert^2 ,$$
> and the limit $\lambda \to 0$ gives the least-squares fit of minimum norm.

Papers differ in how they normalize the features and the penalty; the form above follows this wiki's [[Notation|notation]].

## Where it comes from

[[rahimi2007random]] introduced random features as a cheap approximation to a kernel machine. In their construction the features are random Fourier features, and the inner product between the feature vectors of two inputs converges to a shift-invariant kernel as the number of features grows. The same holds in general: as $N \to \infty$, the inner product of the feature vectors converges to the kernel

$$K(x, x') = \mathbb{E}_w \left[ \varphi(w^\top x) \, \varphi(w^\top x') \right],$$

so random features regression with many features approximates kernel ridge regression with $K$ (see [[Kernel methods]]).

## Why theory uses it

- **Three sizes are separate.** The number of parameters $N$, the number of samples $n$ and the input dimension $d$ can be varied independently, which plain [[linear regression]] does not allow.
- **It is a network without feature learning.** It isolates what a network can do with the features it starts with (see [[Lazy and rich regimes]]).
- **It is exactly solvable** when all three sizes are large and proportional.

> [!theorem] Exact asymptotic test error ([[mei2022generalization]])
> For inputs uniform on a sphere in $\mathbb{R}^d$ and random features of the form $\varphi(w_j^\top x)$, the test error of ridge regression is computed exactly in the limit $N, n, d \to \infty$ with $N/d$ and $n/d$ fixed. The formula reproduces the double descent curve. The authors describe the model as the first analytically tractable one to capture all the features of double descent without assuming an ad hoc misspecification structure.

## What it reproduces

- **[[Double descent]].** The trainable parameters are the $N$ readout coefficients, so the interpolation threshold is at $N = n$, and the asymptotic formula of [[mei2022generalization]] has its peak there when the penalty is small. [[hastie2022surprises]] obtain the same behaviour for features $\varphi(Wz)$ in their non-linear model.
- **The sources of the peak.** [[dascoli2020double]] decompose the test error of this model into a bias and the variances due to data sampling, label noise and initialization, and show which of them produce the peak.

## What it leaves out

By construction the features do not adapt to the data. Everything that depends on features changing during training is outside the model: see [[Limitations of the kernel regime]] and the hub on [[feature learning]].

## Check your understanding

> [!question]- Where is the interpolation threshold of the random features model, and why there?
> At $N = n$. Only the $N$ readout coefficients are trained, and $n$ generic linear equations in $N$ unknowns can all be satisfied once $N \ge n$.

> [!question]- Why does the model become a kernel method when the number of features is large?
> The prediction depends on the features only through inner products of feature vectors, and by the law of large numbers these converge to the kernel $K(x, x')$ as $N \to \infty$.
