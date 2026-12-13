---
type: framework
summary: "An infinitely wide fully connected network with Gaussian weights is a Gaussian process at initialization, with a covariance that a deterministic recursion computes."
aliases: [NNGP]
home:
  - "[[Feature learning]]"
  - "[[Frameworks]]"
prerequisites:
  - "[[Kernel methods]]"
  - "[[Gaussian processes]]"
review: draft
---

> [!claim]
> A fully connected network with independent Gaussian weights and biases becomes a Gaussian process as its width goes to infinity, and a deterministic recursion computes the covariance from the depth, the activation and the two variances.

The **neural network Gaussian process**, derived by [[lee2018deep]] and proved to be the limit of the network's prior by [[matthews2018gaussian]], is the distribution over functions that an infinitely wide network induces through its prior over weights and biases. For any finite set of inputs, the outputs of the network are jointly Gaussian in the limit, with mean zero and a covariance $K^{(L)}$ that follows a recursion through the layers. The recursion integrates a two-dimensional Gaussian at each layer, so the covariance of a deep network can be computed without instantiating it, and Bayesian regression with the network's prior becomes a matrix computation rather than a training run.

The limit is exact for the prior at initialization. It is not a statement about a network trained by gradient descent, and it is not a bound that holds at finite width. The kernel is fixed by the architecture and the initialization, which is what makes it tractable and also what leaves feature learning outside it. The single-hidden-layer case goes back to Neal: [[lee2018deep]] date it to Neal (1994a) and [[matthews2018gaussian]] to Neal (1996), which asks for bounded activity variance.

```widget
id: wide-network-output-distribution
caption: The probability density of the output of a ReLU network with one hidden layer at a single input, over its random weights, next to the normal density that [[Wide fully connected networks converge to a Gaussian process]] gives as the limit. The network has the [[Gaussian initialization of a fully connected network]] with $\sigma_w^2 = 2$ and no bias. The area is a simulation with 4000 random hidden layers of width $m$. At a small width the density has a sharp peak at zero and heavy tails; as the width grows it approaches the bell curve.
```

## The idea

The argument of [[lee2018deep]] is as follows. Write the pre-activation of unit $i$ in layer $1$ as

$$z^{(1)}_i(x) = b^{(1)}_i + \sum_{j=1}^{d} W^{(1)}_{ij} x_j,$$

and in layer $l \ge 2$ as

$$z^{(l)}_i(x) = b^{(l)}_i + \sum_{j=1}^{m_{l-1}} W^{(l)}_{ij} \, \varphi\bigl(z^{(l-1)}_j(x)\bigr).$$

With the weights and biases of [[Gaussian initialization of a fully connected network]], $z^{(1)}_i(x)$ is exactly Gaussian, because it is a linear combination of Gaussian weights and a Gaussian bias. For $l \ge 2$, the pre-activation is a sum of $m_{l-1}$ independent and identically distributed terms once the previous layer is fixed, plus a Gaussian bias. The central limit theorem then makes $z^{(l)}_i(x)$ Gaussian as $m_{l-1} \to \infty$, and the same argument applied to finitely many inputs makes the collection of outputs a Gaussian process. The mean is zero because the weights and biases have mean zero.

For $l \ge 2$, the covariance follows from the same calculation. Conditional on the previous layer, the weights of layer $l$ are independent of it, so

$$\mathbb{E}\bigl[z^{(l)}_i(x) \, z^{(l)}_i(x')\bigr] = \sigma_b^2 + \sigma_w^2 \, \mathbb{E}\Bigl[\varphi\bigl(z^{(l-1)}_i(x)\bigr) \, \varphi\bigl(z^{(l-1)}_i(x')\bigr)\Bigr].$$

At $l = 1$ there is no previous activation to average over, and the covariance is the base case $K^{(1)}(x,x') = \sigma_b^2 + \sigma_w^2 x^\top x' / d$. The remaining expectation for $l \ge 2$ is over the joint distribution of two values of the previous layer. If that layer is already a Gaussian process, the pair is bivariate Gaussian, and its distribution is fixed by the three numbers $K^{(l-1)}(x,x)$, $K^{(l-1)}(x',x')$ and $K^{(l-1)}(x,x')$. This closes the recursion of the [[Neural network Gaussian process (definition)|neural network Gaussian process]]: no quantity beyond the kernel of the previous layer is needed.

The induction is not a proof at finite width. For $l \ge 2$, the previous layer is Gaussian only in the limit, and [[matthews2018gaussian]] point out in Section 2.3 that for finite width the activations of a layer do not have a multivariate normal distribution; the rate at which the limit is approached could affect the next layer. The theorem below therefore takes all widths to infinity together and proves the convergence, rather than assuming that each layer is Gaussian.

The computation is cheap once the kernel is written down. For $n$ training inputs and $n_{\mathrm{test}}$ test inputs, the recursion evaluates a two-dimensional integral for each pair at each layer. [[lee2018deep]] describe in Section 2.5 a lookup table in the variance and the correlation that is built once, after which the remaining work is $O\bigl(L\,(n^2 + n\,n_{\mathrm{test}})\bigr)$, and they note that the whole computation is deterministic and differentiable in the hyperparameters.

## A worked example

Take a network with $L = 2$, the ReLU activation and $\sigma_b^2 = 0$, and two inputs of squared norm $d$ whose correlation is

$$\rho = \frac{x^\top x'}{d}.$$

> [!notation]
> - $\rho$ — the correlation $x^\top x' / d$ of two inputs of squared norm $d$.

Then $K^{(1)}(x,x') = \sigma_w^2 \rho$ and $K^{(1)}(x,x) = K^{(1)}(x',x') = \sigma_w^2$. The recursion for the ReLU activation can be integrated, and the result is the closed form below.

![[The ReLU neural network Gaussian process kernel has a closed form]]

In this example the angle $\psi^{(1)}$ is $\arccos \rho$, and

$$K^{(2)}(x,x') = \frac{\sigma_w^4}{2\pi} \Bigl( \sin \psi^{(1)} + \bigl(\pi - \psi^{(1)}\bigr) \cos \psi^{(1)} \Bigr).$$

The integral over the Gaussian pair is gone: the kernel at layer $2$ is an elementary function of the correlation of the inputs. A network with a single hidden layer already has a non-trivial kernel, and each further layer composes the same operation with the kernel of the layer below.

## Formal statement

The heuristic argument of the previous sections assumes what it is trying to prove at each layer, which is why [[matthews2018gaussian]] take all the widths to infinity together instead of one layer after another.

![[Wide fully connected networks converge to a Gaussian process]]

The theorem needs the activation to be continuous and to have [[activation with a linear envelope|a linear envelope]], and it lets the width of each hidden layer grow at its own rate, as long as every width function is strictly increasing. Its conclusion is convergence in distribution over a countable set of inputs. It does not give a rate, and it does not say that the sample paths are continuous or bounded; [[matthews2018gaussian]] restrict themselves to countable input sets in Section 2.2, which leaves continuity, boundedness and differentiability of the sample paths outside their result.

## What it has explained

### Bayesian regression without training

A Gaussian process prior gives a posterior in closed form, and [[lee2018deep]] review the standard formulas in Section 2.4. With the [[Neural network Gaussian process (definition)|NNGP]] as the prior, the predictive distribution at a test input $x'$ is Gaussian with mean and covariance

$$\begin{aligned} \mu(x') &= K(x', X) \bigl(K(X, X) + \sigma^2 I\bigr)^{-1} y, \\ \hat K(x') &= K(x', x') - K(x', X) \bigl(K(X, X) + \sigma^2 I\bigr)^{-1} K(X, x'), \end{aligned}$$

where $X$ holds the training inputs, $y$ the training labels, and $\sigma^2$ the variance of the observation noise.

> [!notation]
> - $\mu(x')$ — the posterior mean of the output at the test input $x'$.
> - $\hat K(x')$ — the posterior variance of the output at the test input $x'$, computed from the training sample.

This is ordinary Gaussian process regression; the content of the correspondence is that it is also exact Bayesian inference for the infinitely wide network, so no Markov chain and no gradient descent are needed. [[lee2018deep]] use it on MNIST and CIFAR-10, treating classification as regression on the labels, and report that it is competitive with trained networks; [[matthews2018gaussian]] compare the posterior of a finite Bayesian network, computed by Hamiltonian Monte Carlo, with the Gaussian process posterior on six small datasets and report close agreement on five.

![[Trained networks approach the neural network Gaussian process as width grows]]

The same construction gives a predictive variance for every test point. [[lee2018deep]] note that for conventional neural networks capturing this uncertainty is challenging, and report that the Gaussian process's variance is strongly correlated with the realized error.

![[Neural network Gaussian process uncertainty tracks prediction error]]

### Convolutional networks

The correspondence is not confined to fully connected layers. [[novak2019bayesian]] derive the Gaussian process of a Bayesian convolutional network with many channels, with and without pooling, for strided convolutions and for two kinds of padding, and prove convergence as the number of channels in every hidden layer grows together. They show that, without pooling, the Gaussian process of a convolutional network and that of a locally connected network with the same topology are identical, so translation equivariance plays no role in the infinite-channel prior. They also report that trained finite convolutional networks often approach their Gaussian process limit as the number of channels grows, but that a carefully tuned trained convolutional network can outperform it.

### Signal propagation

The recursion for $K^{(l)}$ is the same recurrence that appears in the mean-field theory of signal propagation in random networks. [[lee2018deep]] use this in Section 3.2: the accuracy of the NNGP depends on the weight and bias variances in the way that the phase diagram of [[signal propagation at initialization]] predicts, and the best-performing settings lie near the critical line that separates the phases. For the tanh activation these are the ordered and chaotic phases: in the ordered phase the kernel becomes constant across inputs as depth grows, and in the chaotic phase it keeps a fixed correlation below one. For ReLU the two phases are bounded and unbounded, and every pair of inputs becomes asymptotically correlated.

## Relation to other ideas

The NNGP is the prior-side counterpart of the [[neural tangent kernel]]. [[jacot2018neural]] show that, at initialization and in the same infinite-width limit, the output functions tend to centred Gaussian processes with a covariance $\Sigma^{(L)}$ (Proposition 1), and that the limiting neural tangent kernel obeys a recursion in which the term added at each layer is the Gaussian process covariance of that layer (Theorem 1). At the top layer that term is the same covariance that the NNGP uses, in the source's parametrization with unit weight variance. The NNGP is the Gaussian process of the network's output at initialization; the neural tangent kernel is the kernel that governs the network's evolution under gradient descent (Theorem 2).

The NNGP belongs to the family of [[kernel methods]]. The kernel regime that the neural tangent kernel describes, and its limitations, are the subject of [[lazy and rich regimes]] and [[limitations of the kernel regime]]. The NNGP also gives a concrete prior for [[Bayesian deep learning]], and it is one of the [[infinite-width limits]].

## How far from Gaussian the activations of one network are

The limit averages over the weights at a fixed set of inputs. A different average gives a statement about one random network as its input varies, and that statement comes with a rate. Averaged over the weights, the squared cumulants of order three and above of a layer's preactivation, as a function of a Gaussian input at fixed weights, vanish as the width grows, so a typical draw of the weights is close to Gaussian:

![[Cumulants of the preactivations of a wide random network decay with the width]]

This is a different statement from [[Wide fully connected networks converge to a Gaussian process]]: there the output itself is averaged over the weights at fixed inputs, while here the cumulants are taken over the input at fixed weights and their squared size is averaged over the weights. What the rate buys is a way of computing the network's expected output without drawing inputs at all. Instead of averaging the output over samples, a procedure tracks the low-order cumulants of each layer and reads the mean off the last one, and for a wide enough network it reaches a target mean squared error in the time sampling needs for the same accuracy:

![[Cumulant propagation matches sampling at estimating the expected output of a wide random MLP]]

Keeping the cumulant tensor of the largest order in a factored form, the lower orders being left unfactored, makes that a factor of the width cheaper than sampling, once the target error is of order one over the squared width:

![[The factorized cumulant propagation procedure is a factor of the width faster than sampling]]

The three statements are for polynomial activations and for the weights at initialization; [[wu2026estimating]] reports experiments on ReLU networks of width up to 256 and does not claim its guarantees for a partly trained network (Sections 6.2 and 7.2).

## Where it stops working

- **It is a statement about the prior, not about training.** The theorem describes the distribution of the output at initialization. [[lee2018deep]] say in Section 4 that whether gradient-based training approximates Bayesian inference is an open question, and [[matthews2018gaussian]] compare Bayesian posteriors, not trained networks.
- **The kernel is fixed, so no features are learned.** [[matthews2018gaussian]] argue in Section 7 that a Gaussian process with a fixed kernel does not use a learnt hierarchical representation, quoting MacKay and Neal on Gaussian processes not learning hidden features. On convolutional networks, [[novak2019bayesian]] show in Section 5.1 that the infinite-channel prior does not distinguish a convolutional network from a locally connected one without pooling.
- **The limit is asymptotic.** The theorem gives no rate, and at finite width the network is not a Gaussian process. [[matthews2018gaussian]] measure the distance with maximum mean discrepancy and find that it falls as the width grows but more slowly as depth grows, in Section 4.
- **Depth can wipe out the kernel's dependence on the input.** The recursion approaches a fixed point as $l$ grows. [[lee2018deep]] describe in Section 3.2 the ordered and chaotic phases for the tanh activation, in which the kernel becomes constant or keeps only a fixed correlation, and note that for ReLU every pair of inputs becomes asymptotically correlated. In their experiments, beyond the depth at which the difference between $K^{(l)}$ and its fixed point falls below numerical precision, accuracy degrades to chance.
- **Architecture enters through the kernel, and not every architecture has a tractable one.** [[novak2019bayesian]] show that pooling changes the kernel and that computing it may require pixel-to-pixel covariances, which they estimate by Monte Carlo rather than in closed form.
- **Only countable sets of inputs are covered.** [[matthews2018gaussian]] state in Section 2.2 that continuity, boundedness and differentiability of the sample paths are outside their result.