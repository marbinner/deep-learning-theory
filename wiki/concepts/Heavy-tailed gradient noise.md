---
type: concept
summary: The claim that the noise of stochastic gradient descent has power-law tails, the theory that makes the iterates of SGD heavy-tailed even when the data have finite moments of every order, and the measurements for and against.
home: "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent]]"]
frameworks: []
models: ["[[Linear regression]]"]
explains: []
status: contested
review: draft
---

> [!claim]
> The stochastic gradient noise of deep networks has been measured to have a tail index far below two, and for SGD on linear regression the iterates provably converge to a stationary distribution with a power-law tail whose index is set by the learning rate and the batch size; the measurements disagree about large batch sizes.

**Heavy-tailed gradient noise** is the claim that the noise of [[Stochastic gradient descent (definition)|stochastic gradient descent]] has tails that fall as a power law rather than as a Gaussian, so that its variance need not exist. The noise at step $t$ is the difference between the gradient on the minibatch and the gradient on the whole training sample, and the standard continuous-time account of SGD treats it as Gaussian with a finite variance and replaces it by a Brownian motion, which requires that the classical central limit theorem apply ([[simsekli2019tail]], Section 1). [[simsekli2019tail]] argues that this fails in deep learning: the measured noise has a tail index far below two, and the paper proposes to drive the process by a stable Lévy motion instead, whose jumps let it leave a basin in a time that depends on the width of the basin and not on its depth. The claim matters beyond the approximation: if it holds, the label "noise" covers a mechanism that decides which minima training visits, and the theory makes the learning rate and the batch size, and not only the data, set the tail index ([[gurbuzbalaban2021heavy]], Theorem 4).

Two different objects are called heavy-tailed in this literature, and the page keeps them apart. The **gradient noise** is a random vector at a fixed parameter value, and its distribution is measured. The **iterates** are the parameters themselves over a long run, and their stationary distribution can be heavy-tailed even when the data have finite moments of every order, because the update multiplies the parameters by a random matrix. The second fact is proved for linear regression; the first is measured in networks.

## Intuition

A [[Heavy-tailed distribution|heavy-tailed]] random variable has a tail that decays more slowly than any exponential. The classical example is a power law, $\mathbb{P}(Z \ge v) \sim c\,v^{-\alpha}$ for large $v$, and the exponent $\alpha$ is the [[Tail index|tail index]]: the smaller it is, the heavier the tail. A Gaussian has a tail that falls like $\mathrm{e}^{-v^{2}/2}$, so the two are not close in the far tail however similar they look near the mean. The practical difference is the moments. For an $\alpha$-stable law with $0 < \alpha < 2$ the moment of order $r$ is finite exactly when $r < \alpha$, so a tail index below two means an infinite variance, and a tail index below one means not even a finite mean.

Why should the noise of SGD be anywhere near such a distribution? An average of $B$ independent terms is Gaussian in the limit of large $B$ if each term has a finite variance. Two things can go wrong. The per-example gradients can themselves have infinite variance, in which case the classical central limit theorem does not apply and the generalized one gives a stable law instead ([[simsekli2019tail]], Section 1). A stable law is defined by the property that a sum of independent copies has the same distribution up to a scale and a shift ([[panigrahi2019non]], Section 2), so averaging copies leaves the index unchanged and only rescales the noise. [[simsekli2019tail]] measures an estimated index that barely changes when the minibatch grows from one to the whole training set.

The second mechanism does not need heavy-tailed noise at all. The SGD update is not the parameters plus noise; it is a random linear map applied to the parameters, plus noise. On a quadratic objective that map is the identity minus the learning rate over the batch size times the sample covariance of the batch. A batch whose sample covariance is small in some direction gives a map that barely contracts that direction, a batch whose covariance is large contracts it strongly, and the product of many such maps has a growth rate per step. [[hodgkinson2021multiplicative]] isolates this **multiplicative noise** and shows that it produces power-law tails in the stationary distribution even when the data and the additive noise are light-tailed. [[gurbuzbalaban2021heavy]] proves the same for SGD on linear regression and gives the tail index explicitly.

## The smallest model that shows it

The smallest model is linear regression, where the noise can be written down. Let the data be $n$ pairs $(x_i, y_i)$ with $x_i \in \mathbb{R}^p$ and $p = d$, let the loss be the squared error, and run [[One pass over the data in minibatches|one pass over the data]] with minibatches of size $B$ and learning rate $\eta$. A step of SGD is

$$\theta_t = \theta_{t-1} - \frac{\eta}{B}\sum_{i \in G_t} x_i \left( x_i^\top \theta_{t-1} - y_i \right) = \left( I - \frac{\eta}{B}\sum_{i \in G_t} x_i x_i^\top \right) \theta_{t-1} + \frac{\eta}{B}\sum_{i \in G_t} y_i x_i ,$$

with $G_t$ the minibatch of step $t$: a linear recursion with a random matrix multiplying the parameters and a random vector added to them. The matrix is $I$ minus the learning rate over the batch size times an empirical covariance, so its eigenvalues are one minus the learning rate times the curvature of the batch along that direction. Along a direction in which the batch has little curvature the eigenvalue is close to one, so that direction is barely contracted and the noise added there is carried along by later steps; along a direction of large curvature the eigenvalue is small, or negative when the learning rate times the curvature exceeds one, and the direction is contracted at every step. That is the mechanism, and the tail of the resulting stationary distribution is what the two theorems below determine.

The quadratic also shows what the tail index depends on. The curvature of the population objective is the covariance of the inputs, so a larger input variance is a sharper quadratic, and the step size and the batch size set how far a single step can move. For a given batch size, [[gurbuzbalaban2021heavy]] finds a critical learning rate: below it the tail index exceeds two and the variance of the iterates is finite, at it the index is two, and above it the index falls below two and the variance is infinite, as long as the iteration still converges.

This is a model of regression, not of a network. The paper's own experiments on networks are the bridge, and they are experiments: a fully connected network on MNIST and CIFAR-10 and an 11-layer VGG on CIFAR-10 show the tail index falling as the ratio of learning rate to batch size grows in most layers, while layers 1, 9 and 10 show Gaussian behaviour and the correlation is less clear in the last, linear layer ([[gurbuzbalaban2021heavy]], Section 4).

## Formal statement

The two definitions first. The first is the property the measurements are about, and the second is the exponent they estimate.

![[Heavy-tailed distribution]]

![[Tail index]]

The measurements are two experiments, and they disagree. The first finds the noise heavy-tailed in every configuration it tries, and reports that a larger minibatch does not change that.

![[Gradient noise in deep networks is heavy-tailed]]

![[The tail index of gradient noise does not rise with the minibatch size]]

The second experiment applies two Gaussianity tests instead of estimating an index, and finds the noise accepted as Gaussian for large batches, at least early in training.

![[Gradient noise is Gaussian for large minibatches early in training]]

The theory is about the iterates, not the noise at a point. For linear regression the stationary distribution is proved to be heavy-tailed, and the index is given a formula in terms of the distribution of the random matrix.

![[SGD iterates on linear regression converge to a heavy-tailed stationary distribution]]

Under isotropic Gaussian inputs the growth function is explicit, and the index is proved to move monotonically with the batch size, the learning rate and the curvature.

![[The tail index of the SGD stationary distribution rises with the batch size and falls with the step size and curvature]]

## Evidence and limits

The disagreement is about the noise at large batch sizes, and the two papers measure it in different ways. [[simsekli2019tail]] estimates a tail index with an estimator that is consistent when the noise is stable, on fully connected networks and AlexNet, with minibatches up to the full training set. [[panigrahi2019non]] applies Gaussianity tests to projections of the noise, on a three-layer network, AlexNet, ResNet18 and VGG16, and reports Gaussian noise for batch size 4096 throughout training and for 256 early in training. Each paper reports its own architectures, datasets and batch sizes, and the two conclusions are opposed; the page reports both, each with the setting its note records.

> [!contested]
> [[Gradient noise in deep networks is heavy-tailed]] and [[The tail index of gradient noise does not rise with the minibatch size]] report a tail index far below two at every batch size tested, while [[Gradient noise is Gaussian for large minibatches early in training]] reports that the noise passes Gaussianity tests for batch sizes of 256 and above. [[panigrahi2019non]] adds an argument that the tail-index estimator used by [[simsekli2019tail]] assumes the stability it is meant to detect, and that its coordinates need not be independent.

What the theory does not claim:

- **It is a theorem about linear regression.** The two results above are stated for a quadratic objective and one pass over the data; what [[gurbuzbalaban2021heavy]] and [[hodgkinson2021multiplicative]] add beyond that is experiments on networks and general bounds for Lipschitz stochastic optimizers, not the sharp formula. A tail index measured in a network is an observation of that network.
- **It is about the stationary distribution, not a finite run.** The theorems describe the law that the iterates approach as the number of steps grows at fixed parameters. Nothing in them says that a training run of a fixed length reaches it, and the source names an extension to finite sums and to decaying step sizes as open.
- **It does not say that every optimizer produces heavy tails.** [[gurbuzbalaban2021heavy]] reports that RMSProp gives estimates around two, that is, Gaussian, in the same synthetic regression in which SGD gives a small index, and that SVRG converges to the minimizer, so that its stationary distribution is degenerate. [[hodgkinson2021multiplicative]] notes that the geometric decay inside momentum and Adam can prevent the multiplicative fluctuations, and cites the observation that the noise is typically Gaussian for large batches as incompatible with a purely additive stable-noise account.
- **It is layer-dependent.** In the VGG experiments of [[gurbuzbalaban2021heavy]] the index correlates with the ratio of learning rate to batch size in most layers but layers 1, 9 and 10 show Gaussian behaviour, so the claim is not of one index for a whole network.
- [[gurbuzbalaban2021heavy]] links a smaller index to a larger probability of escaping a basin and reads the dependence on curvature as an alternative view of why SGD prefers flat minima; the two quantities are related by that argument and are not the same measurement.

No figure of this wiki computes a tail index or plots the distribution of gradient noise, so the page shows none.

## Relation to other ideas

Heavy-tailed gradient noise is one answer to what the stochasticity of SGD does, and it sits beside [[SGD noise]], the page on the scale and covariance of the noise, which describes the second moment that the tail index below two removes. The continuous-time form of the claim is [[Stochastic differential equation approximations of SGD]]: the Brownian-driven Langevin approximation assumes the Gaussian noise that [[simsekli2019tail]] rejects, and the stable-driven alternative assumes the tail index that the measurements estimate.

The consequence that the literature draws from the claim is about which minima are found. [[simsekli2019tail]] uses the metastability theory of Lévy-driven diffusions to argue that a heavy-tailed noise makes the time to leave a basin depend on its width rather than its depth, and [[gurbuzbalaban2021heavy]] states the same link through the escape probability that grows as the tail index falls. That is the connection to [[Implicit regularization of SGD]] and to [[Flat minima]], both of which are hypotheses about the minima that stochastic training selects.

The algorithm parameters that the theory singles out are the learning rate and the batch size, through their ratio, which is the subject of [[Batch size and learning rate scaling]]. The stationary-distribution view also bears on [[SGD as a Bayesian sampler]], whose subject is the distribution that a fixed-step-size method approaches.
