---
type: framework
summary: "The kernel that governs gradient descent on a network in the infinite-width, lazy limit."
aliases: [NTK]
home:
  - "[[Frameworks]]"
  - "[[Training dynamics]]"
prerequisites: ["[[Kernel methods]]", "[[Neural network Gaussian process]]"]
review: draft
---

> [!claim]
> An infinitely wide network trained by gradient descent is a kernel method: its output follows kernel gradient descent with a kernel fixed by the architecture and the initialization, and at convergence its mean prediction is the kernel regression predictor, with a Gaussian fluctuation left by the initialization.

The **neural tangent kernel** is the kernel that measures how similar two inputs are through the gradients of a network's output with respect to its parameters. It is the object that makes the training of a very wide network exactly solvable. Gradient descent changes the parameters, and the parameters change the output; the chain rule puts the tangent kernel between the two, so that training in function space is [[Kernel gradient descent|kernel gradient descent]]. At finite width the kernel is random and moves, but as the width grows it concentrates on an explicit limit and stops moving, and then the training trajectory and the final function are those of a kernel method. For the squared loss the trajectory is linear. Positive definiteness of $\Theta$ decides whether training converges (Section 3 of [[jacot2018neural]]) and its eigenvalues how fast (Section 5 of [[jacot2018neural]]); the function selected is the one nearest to the initialization in the reproducing kernel Hilbert space of $\Theta$ (Section 5 of [[jacot2018neural]]; Section 3 of [[woodworth2020kernel]]); and rotational invariance limits what the kernel can learn (Section 1.4 of [[ghorbani2021linearized]]).

```widget
id: tangent-kernel-at-initialization
caption: The [[Neural tangent kernel (definition)|neural tangent kernel]] of a ReLU network with one hidden layer between two inputs, against the angle between them. The curve is the deterministic limit of [[The tangent kernel of a wide network converges to a deterministic limit at initialization]], evaluated in closed form for this network without a bias. The band and the thin line are a simulation: nine in ten of 200 random networks of width $m$ lie in the band, and the line is one of them. Widen the network and the band closes around the curve.
```

## The idea

A network computes $f(x; \theta)$ with parameters $\theta$. A small change of the parameters changes the output to first order by the inner product of the change with the gradient of the output, so the gradient with respect to the parameters is the feature map of the model: it says how a unit of parameter change moves the function at $x$. Two inputs are close for training when their gradients point in the same direction, and the object that records this is

$$\hat\Theta_t(x, x') = \nabla_\theta f(x; \theta_t)^\top \nabla_\theta f(x'; \theta_t).$$

This is the [[Neural tangent kernel (definition)|neural tangent kernel]] at the current parameters.

![[Neural tangent kernel (definition)]]

Under gradient flow on the squared loss, the chain rule turns the parameter update into an update of the outputs. The next result makes this exact, at every width and every time.

![[Gradient flow on a network follows kernel gradient descent with its tangent kernel]]

The equation is a linear differential equation for the outputs on the training inputs, but its matrix $\hat\Theta_t$ is not fixed: it is random at initialization and it changes as the parameters move. The two theorems of the next section remove both difficulties in the infinite-width limit.

## The kernel in the infinite-width limit

The first fact is that the random kernel at initialization concentrates. For a fully connected network with the scaling of the [[NTK parameterization]], [[jacot2018neural]] show that the kernel is an average of many nearly independent contributions, and that it converges to an explicit deterministic kernel whose recursion is built from the covariance of the Gaussian process at each layer and the covariance of the activation derivatives.

![[The tangent kernel of a wide network converges to a deterministic limit at initialization]]

The recursion has a direct reading. $C^{(l)}$ is the covariance of the pre-activation at layer $l$ at initialization, the same kernel as the [[Neural network Gaussian process]], and $D^{(l)}$ is the covariance of the activation derivatives. The product $\Theta^{(l)} D^{(l+1)}$ is the part of the tangent kernel that comes from the parameters below layer $l+1$, and $C^{(l+1)}$ is the part that comes from the weights and biases of layer $l+1$ itself (Remark 4 of [[jacot2018neural]]). Depth enters only through these two covariances, so the limiting kernel is fixed by the activation, the depth and the variance of the initialization, and not by the data.

The second fact is that the kernel does not move during training, in the same limit ([[jacot2018neural]]). This is the lazy part of the result: each individual weight and hidden activation moves by a vanishing amount, so the first-order expansion stays accurate, while the number of units grows so that their collective effect on the output is finite (Appendix A.2 of [[jacot2018neural]]; Section 2.4 of [[lee2019wide]]).

![[The neural tangent kernel stays constant during training in the infinite-width limit]]

The two statements together give what [[jacot2018neural]] set out to show: in the limit the equation above has a constant matrix, so training is kernel gradient descent with the fixed kernel $\Theta$. The trajectory is then the solution of a linear system, and the only thing left to check is whether the kernel is non-degenerate on the data. For a non-polynomial activation and depth at least two it is, on the sphere.

![[The limiting neural tangent kernel is positive definite on the sphere]]

Positive definiteness makes the cost strictly decrease except at critical points, and if the cost is convex and bounded below, the trajectory converges to a global minimum (Section 3 of [[jacot2018neural]]). The statement is about the restriction to the sphere, the setting in which [[jacot2018neural]] prove it, and it needs a non-polynomial activation: a polynomial one gives a degenerate kernel for some input dimensions.

## A worked example

The smallest network that shows the mechanism is two layers deep with no biases. Write

$$f(x; \theta) = \frac{1}{\sqrt{m}} \sum_{j=1}^{m} a_j\, \varphi\left(\frac{w_j^\top x}{\sqrt{d}}\right),$$

with the $a_j$ and the entries of the $w_j$ drawn independently from $\mathcal{N}(0, 1)$, and set $\beta = 0$. The parameters are the $a_j$ and the $w_j$. The gradients are

$$\nabla_{a_j} f = \frac{\varphi(w_j^\top x / \sqrt{d})}{\sqrt{m}}, \qquad \nabla_{w_j} f = \frac{a_j\, \psi(w_j^\top x / \sqrt{d})\, x}{\sqrt{m}\,\sqrt{d}},$$

where $\psi$ is the derivative of the activation, declared with the result above. Hence

$$\hat\Theta(x, x') = \frac{1}{m}\sum_{j=1}^{m} \varphi_j(x)\,\varphi_j(x') + \frac{1}{m}\sum_{j=1}^{m} a_j^2\, \psi_j(x)\,\psi_j(x')\, \frac{x^\top x'}{d},$$

writing $\varphi_j(x) = \varphi(w_j^\top x/\sqrt{d})$ and $\psi_j(x) = \psi(w_j^\top x/\sqrt{d})$. The first sum averages a function of the input pair over the hidden units, and the second averages the same kind of function multiplied by the inner product of the inputs. By the law of large numbers, as $m \to \infty$,

$$\Theta(x, x') = C(x, x') + D(x, x')\, \frac{x^\top x'}{d},$$

where $C(x, x') = \mathbb{E}[\varphi(g(x))\varphi(g(x'))]$ and $D(x, x') = \mathbb{E}[\psi(g(x))\psi(g(x'))]$, and $g$ is the centred Gaussian process with covariance $C^{(1)}(x, x') = x^\top x'/d$. This is the recursion of the theorem for two layers. The parameters have disappeared: the kernel depends on the initialization only through these two Gaussian expectations.

Training on a finite sample now has a closed form. The outputs on the training inputs solve

$$f_t(X) = y + \exp\left(-\eta t\, \Theta(X, X)\right)\left(f_0(X) - y\right),$$

so each kernel principal component of the initial error decays at the rate of its eigenvalue of $\Theta(X, X)$. At a test input the prediction is the kernel regression value $\Theta(x, X)\Theta(X, X)^{-1}y$ plus the residual of the kernel regression of the initial function. The first term is the mean of the limit; the second is a Gaussian fluctuation over initializations, with the covariance of the result below.

The source's numerical experiment is a direct check. For a depth-4 network with ReLU units, ten initializations at width 500 and ten at width 10000, the kernel at width 10000 is smoother and varies less across initializations, and after 200 gradient steps it has moved much less than the kernel at width 500, which grows during training (Section 6.1 of [[jacot2018neural]]).

> [!notation]
> - $a_j$ — the output weight of hidden unit $j$ in the worked example.

## What it has explained

The main payoff is that the trained function itself is a kernel method, not merely that its dynamics can be written with a kernel. The next result of [[arora2019exact]] makes the equivalence non-asymptotic: with a width that is a suitable polynomial in the number of samples and in the conditioning of the kernel matrix, the prediction of the trained network is within a given accuracy of the kernel regression predictor, at any given test input.

![[A wide ReLU network trained by gradient flow is the neural tangent kernel regression predictor]]

Three things follow from the equivalence, and each is a property of the kernel method with $\Theta$.

- **Convergence to zero training error**, when $\Theta(X, X)$ is positive definite ([[The limiting neural tangent kernel is positive definite on the sphere]]), because kernel regression with a positive-definite kernel matrix interpolates the labels.
- **The selection among interpolating functions.** The limit is the element of the reproducing kernel Hilbert space of $\Theta$ nearest to the initialization, so the kernel, and not an explicit penalty, decides which interpolant is reached (Section 3 of [[woodworth2020kernel]]; Section 5 of [[jacot2018neural]]).
- **The generalization behaviour**, which is that of the kernel method with $\Theta$ (Section 3 of [[arora2019exact]]).

The kernel also predicts the whole distribution of the trained network over random initializations, not only its mean. At every time, in the limit, the output of the linearization is Gaussian, with mean $\Theta(x, X)\Theta(X, X)^{-1}\bigl(I - \exp(-\eta t\,\Theta(X, X))\bigr)y$, which tends to the kernel regression predictor as $t \to \infty$, and with a covariance built from the kernel at initialization, as in the result below; the trained network follows the same distribution when the learning rate is below the critical value, for test inputs of norm at most one.

![[The output of a wide network trained on squared loss is a Gaussian process]]

This distribution is not a Bayesian posterior: the functions produced by gradient descent are not samples from the posterior of any probabilistic model, unlike the distribution obtained by training only the readout layer (Section 2.3.1 of [[lee2019wide]]). The distinction matters because the two distributions differ, even though both are Gaussian processes with kernels built from the same network.

The theory also accounts for the empirical observation that finite, practically sized networks follow their linearization. The next result reports the experiments of [[lee2019wide]]: fully connected, convolutional and wide residual networks, two losses and several optimizers, all with the same qualitative agreement.

![[Finite-width networks follow the dynamics of their linearization]]

[[jacot2018neural]] also read the squared-loss trajectory as an account of early stopping: the components of the initial error with large kernel eigenvalues are fitted first, and the components with small eigenvalues, which are the high-frequency and noisier directions, are fitted later. Early stopping keeps the first and avoids the second (Section 5 of [[jacot2018neural]]). This is a mechanism, not a guarantee: it says which directions training reaches first, not that stopping at a particular time is optimal for test error.

## Where it stops working

The first limit is the kernel itself. A fixed kernel is a linear model in its feature space, and [[ghorbani2021linearized]] show that, for inputs uniform on the sphere, the error of any rotationally invariant kernel method is that of regression on polynomials of a bounded degree until the sample size grows as a power of the dimension.

![[Kernel methods need polynomially many samples in the degree of the target]]

The consequence for the neural tangent kernel is direct, because the kernel of a fully connected network with Gaussian initialization is rotationally invariant. A target as simple as the output of a single neuron, $\varphi(w^\top x)$ for a fixed $w$, is not a low-degree polynomial. The theorem then gives a non-vanishing error whenever the sample size is below a fixed power of $d$, so the kernel needs a sample size that grows faster than any fixed power of $d$ to learn it, while a two-layer network represents it exactly with one unit (Section 2.3 of [[ghorbani2021linearized]]). This is a statement about approximation and sample size, not about optimization: it limits what the kernel regime can learn, not what every trained network can learn.

The second limit is the regime, not the width. The limit theorem needs the scaling in which the parameters hardly move. The scale of the initialization, not the width alone, decides whether a model is in that regime. For a homogeneous model whose initial output has bounded norm, the dynamics converge to kernel gradient flow as the initialization scale grows (Section 1.2 of [[chizat2019lazy]]; Section 3 of [[woodworth2020kernel]]); in the models that [[woodworth2020kernel]] studies, the small-scale limit is a different, rich limit, and in its diagonal two-layer linear model the small-scale limit is the minimum $\ell_1$-norm interpolant while the kernel limit is the minimum $\ell_2$-norm one, and the two have different sample complexity (Theorem 1 and Theorem 2). The same paper reports the transition for deep ReLU networks (Section 7), and [[chizat2019lazy]] show that a large output scale produces lazy training for any smooth model whose output is close to zero at initialization, not only for wide networks (Section 2.2).

The empirical limit is that convolutional networks trained in the lazy regime lose a large amount of accuracy.

![[Lazy training degrades the accuracy of convolutional networks]]

The scaled models have the same architecture as the accurate ones; the authors' claim is about the regime, not about the architecture. The authors conclude that the good performance of these networks is not explained by the lazy regime (Discussion).

Even where the kernel is a good description, it can be a few points short of the network, and exact kernels are expensive.

![[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]]

On CIFAR-10 the kernel loses about five points. The authors say this suggests that finite width has benefits and that the regime cannot fully explain neural networks yet (Section 5). The exact computation is polynomial in the sample size, the image area and the depth (Section 4 of [[arora2019exact]]).

The finite-width kernel is not constant either. Away from the limit it changes during training; Jacot's Theorem 2 controls a finite time horizon, while Lee's Theorem 2.1 bounds the change uniformly in time. The experiments show that the relative change of the kernel during training falls as the width grows ([[lee2019wide]], Section 2.4 and Figure 1). The motion of the kernel at finite width is the subject of [[Kernel alignment during training]].
