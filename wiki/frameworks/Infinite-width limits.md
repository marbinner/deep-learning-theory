---
type: framework
summary: "The limits in which networks become exactly solvable, and how they differ from one another."
home: "[[Frameworks]]"
prerequisites: []
review: draft
---

> [!claim]
> An infinitely wide network becomes exactly solvable in one of three limits, and which limit it is depends on the scaling of its output rather than on the width alone: the prior limit, in which the network at initialization is a Gaussian process with a kernel a recursion computes; the lazy limit, in which training is kernel gradient descent with a fixed tangent kernel; and the mean-field limit, in which features move and training is a flow over the distribution of neurons.

A finite network is hard to analyse for two reasons at once: it is non-convex in its parameters, and its behaviour depends on all of them jointly. The infinite-width limits remove one of the two difficulties at a time, and what they leave is exactly what makes a deep network hard. A fully connected network whose weights are independent Gaussians with variances that scale like the inverse width of the layer below becomes, as its width grows, a Gaussian process at initialization: its output at any finite set of inputs is jointly Gaussian, and a recursion through the layers computes the covariance from the depth, the activation and the two variances of the initialization ([[lee2018deep]]; [[matthews2018gaussian]]). Training the same network by gradient descent adds a second limit: in the scaling of the [[NTK parameterization]] the tangent kernel converges to a deterministic limit and stays constant during training, so training is kernel gradient descent with a kernel fixed by the architecture and the initialization ([[jacot2018neural]]). The third limit keeps the parameters moving: with the output scaled by the width instead of its square root, the network is described by the distribution of its neurons, and training becomes a flow of that distribution — a Wasserstein gradient flow for a two-layer network, whose risk is convex in the distribution ([[mei2018mean]]; [[chizat2018global]]). The three limits are not three answers to one question but three exactly solvable models of the same network, and [[chizat2019lazy]] show that the scaling of the output, not the width, is what selects among them. What each limit gives up is as instructive as what it gives: the first two freeze the features and so learn nothing about representation, and the third solves the dynamics but only conditionally and, for more than two layers, without a general convergence theorem.

```widget
id: tangent-kernel-at-initialization
caption: The [[Neural tangent kernel (definition)|neural tangent kernel]] of a ReLU network with one hidden layer between two inputs, against the angle between them. The curve is the deterministic limit of [[The tangent kernel of a wide network converges to a deterministic limit at initialization]]; the band and the thin line are a simulation, nine in ten of 200 random networks of width $m$ lying in the band. This is the convergence the lazy training limit rests on: [[The neural tangent kernel stays constant during training in the infinite-width limit]] says the kernel then stops moving as well. Widen the network and the band closes around the curve.
```

## The idea

### One network, three scalings

The same fully connected network has three infinite-width descriptions, and the difference among them is a choice of scaling. Write a two-layer network with $m$ hidden units, the output weight of unit $j$ named $a_j$ and its first-layer weight vector $w_j$:

$$f(x) = \alpha(m)\sum_{j=1}^{m} a_j\, \varphi\bigl(w_j^\top x\bigr).$$

Three questions decide the limit: what variance the weights are given at initialization, what the output is divided by, and how the parameters move under training. [[chizat2019lazy]] make the second explicit by multiplying the output of any model by a scale $\alpha$ and showing that the training dynamics approach those of the model's linearization around initialization as $\alpha$ grows: lazy training "is due to a choice of scaling, often implicit, that makes the model behave as its linearization around the initialization". For a two-layer network with a centered activation and independent units, they show that whenever $m\,\alpha(m) \to \infty$ the model enters the lazy regime, while the critical scaling $\alpha(m) = 1/m$ converges to "a non degenerate dynamic described by a partial differential equation", the mean-field limit (Section 1.2 of [[chizat2019lazy]]).

The prior limit is orthogonal to this choice: it is a statement about the distribution of the network's output at initialization, before any training, and it holds under the Gaussian initialization with variances that scale like the inverse width of the layer below ([[lee2018deep]]; [[matthews2018gaussian]]). The three limits are compared side by side below.

> [!notation]
> - $a_j$ — the output weight of hidden unit $j$.

### The prior limit: a Gaussian process at initialization

In the prior limit the weights stay random and nothing is trained. Each output of the network is a sum of $m_{l-1}$ independent contributions from the units of the layer below, so the central limit theorem makes it Gaussian as the widths grow, and the covariance follows from the same calculation layer by layer. [[lee2018deep]] derive the recursion by induction, taking the layer widths to infinity in succession; [[matthews2018gaussian]] prove that all the widths may grow together, at different rates, for any activation with a linear envelope.

![[Wide fully connected networks converge to a Gaussian process]]

The theorem is about the prior at initialization: it says nothing about training, and its hypothesis is the Gaussian initialization with the width-scaled variances.

![[Gaussian initialization of a fully connected network]]

![[Activation with a linear envelope]]

The covariance it converges to is the [[Neural network Gaussian process (definition)|neural network Gaussian process]], whose recursion is the subject of the page of that name.

### The lazy limit: the kernel freezes

Training adds the tangent kernel. Under gradient flow on the squared loss the outputs of any network — at any width, at any time — evolve by a linear equation whose matrix is the tangent kernel at the current parameters ([[arora2019exact]], Lemma 3.1; [[jacot2018neural]], Section 3).

![[Gradient flow on a network follows kernel gradient descent with its tangent kernel]]

The equation is exact at every width; what fails at finite width is that its matrix is random and moves ([[jacot2018neural]], Section 1). In the limit both difficulties disappear, one theorem at a time.

![[The tangent kernel of a wide network converges to a deterministic limit at initialization]]

![[The neural tangent kernel stays constant during training in the infinite-width limit]]

The two theorems hold under the [[NTK parameterization]] and the [[Wide hidden layers]] assumption: the weight matrices are divided by the square root of the width of the layer below, and the learning rate does not depend on the width. [[chizat2019lazy]] name this scaling lazy training: for a two-layer network the output scaled by $1/\sqrt{m}$ "leads to lazy training" (Section 3.1, Figure 2), and the appendix of [[jacot2018neural]] explains why the parameters can still learn — each individual activation moves by a vanishing amount while the collective effect of all of them stays significant (Remark 4; Appendix A.2) — and the limit it selects is a kernel method: the trained network is the [[Kernel gradient descent|kernel gradient descent]] predictor of $\Theta$, and the page of the [[Neural tangent kernel]] develops the consequences.

### The mean-field limit: the features move

The mean-field scaling is the critical one: the output is divided by the width rather than its square root, so each neuron contributes an amount of order $1/m$ to the function and, with the learning rate compensating for the same factor, each weight moves by an amount of order one as the width grows ([[mei2018mean]], Section 1.1; [[nguyen2023rigorous]], Section 1.1). The network then depends on its parameters only through their empirical distribution, and the limit object is that distribution.

![[Mean-field limit (definition)]]

The population risk becomes a functional of the distribution, and it is convex in it, because the interaction between two neurons enters through a positive semidefinite kernel ([[mei2018mean]], Section 1.1).

![[The mean-field risk is convex in the distribution of neurons]]

Convexity in the distribution does not make the dynamics trivial: the flow moves mass continuously, so mass cannot move between disconnected regions, and the fixed points of the flow can be more numerous than the minimizers of the risk ([[mei2018mean]], Section 1.1). The limit of the training dynamics is a gradient flow in the space of distributions, the Wasserstein gradient flow.

![[The many-particle limit is a Wasserstein gradient flow]]

Global convergence is a separate question, answered under a homogeneity condition and a separation condition on the initialization ([[chizat2018global]], Theorem 3.3).

![[A separating particle gradient flow converges to a global minimizer]]

The page of the [[Mean-field limit]] collects the quantitative convergence theorems, the examples and the caveats; the point here is only that this is the limit the lazy scaling does not select.

### How the three differ

| | Prior limit | Lazy limit | Mean-field limit |
|---|---|---|---|
| What is solved | the distribution of the output at initialization | the whole training trajectory and the final function | the trajectory of the distribution of neurons |
| Scaling | Gaussian weights, variance $\sim 1/m_{l-1}$ | output scaled so that $m\,\alpha(m) \to \infty$; the [[NTK parameterization]] | output scaled by $1/m$, the critical scaling |
| Features | fixed: the kernel is the prior's | fixed: the kernel does not move | moving: the weights move by order-one amounts |
| Object that has a limit | the output, a Gaussian process | the tangent kernel, a deterministic kernel | the empirical distribution of neurons |
| What training is | nothing; a prior over functions | [[Kernel gradient descent]] with $\Theta$ | a Wasserstein gradient flow of a convex functional |
| Main sources | [[lee2018deep]]; [[matthews2018gaussian]] | [[jacot2018neural]]; [[arora2019exact]] | [[mei2018mean]]; [[chizat2018global]]; [[rotskoff2022trainability]] |

The three limits answer different questions, and the questions do not reduce to one another. The prior limit says what the network computes before training; the lazy limit says what gradient descent computes when the parameters barely move; the mean-field limit says what happens when they move. The mean-field limit is a genuinely nonlinear dynamics, in contrast with the linearized lazy scaling, in which the network is equivalent to a parameterized model that is linear in its parameters ([[nguyen2023rigorous]], Section 1.1), and the prior limit says nothing about training at all.

## A worked example

The smallest setting that shows all three limits at once is a two-layer network with one hidden layer of $m$ ReLU units, no biases, and independent standard normal weights:

$$f(x) = \frac{1}{\sqrt{m}} \sum_{j=1}^{m} a_j\, \varphi\bigl(w_j^\top x\bigr).$$

**The prior limit.** Conditional on the first-layer weights, the output is a sum of $m$ independent Gaussians, so it is Gaussian at every width; the first-layer weights themselves become jointly Gaussian across inputs as $m \to \infty$ by the central limit theorem, which is the mechanism of [[Wide fully connected networks converge to a Gaussian process]] ([[lee2018deep]], Section 2). The covariance of the limit is a two-dimensional integral over a Gaussian, computable in closed form for the ReLU activation.

![[The ReLU neural network Gaussian process kernel has a closed form]]

**The lazy limit.** The tangent kernel of this network is

$$\hat\Theta(x, x') = \frac{1}{m}\sum_{j=1}^{m} a_j^2\, \psi\bigl(w_j^\top x\bigr)\,\psi\bigl(w_j^\top x'\bigr)\, x^\top x' + \frac{1}{m}\sum_{j=1}^{m} \varphi\bigl(w_j^\top x\bigr)\,\varphi\bigl(w_j^\top x'\bigr),$$

where $\psi = \varphi'$ is the derivative of the activation, declared with the convergence theorem above. Each sum is an average of a function of the pair $(x, x')$ over the random weights, so by the law of large numbers both sums converge, and the kernel converges to a deterministic limit fixed by two Gaussian expectations — the recursion of [[The tangent kernel of a wide network converges to a deterministic limit at initialization]] for two layers ([[jacot2018neural]], Theorem 1). Under gradient flow the outputs solve a linear differential equation with this fixed matrix, so the trained network is the kernel regression predictor ([[A wide ReLU network trained by gradient flow is the neural tangent kernel regression predictor]]; [[arora2019exact]], Theorem 3.2), and its output over random initializations is a Gaussian process at every time.

![[The output of a wide network trained on squared loss is a Gaussian process]]

**The mean-field limit.** The same architecture with the output divided by $m$ instead of $\sqrt{m}$,

$$f(x) = \frac{1}{m} \sum_{j=1}^{m} a_j\, \varphi\bigl(w_j^\top x\bigr),$$

is the setting of the two-layer mean-field theory: the empirical distribution of the pairs $(a_j, w_j)$ converges, and the simplest solved case is the classification of two isotropic Gaussians, which a linear classifier cannot separate and for which the mean-field risk is minimized by a symmetric distribution ([[mei2018mean]], Section 2.1; the worked example of the [[Mean-field limit]] page). The three limits thus describe one architecture three ways: as a Gaussian process before training, as a kernel method during training in the lazy scaling, and as a flow over neuron distributions in the critical scaling.

## What it has explained

### Bayesian inference without training

The prior limit turns training into linear algebra. With the Gaussian process of the infinite-width network as the prior, the posterior is Gaussian and computable in closed form, and [[lee2018deep]] report that trained networks approach the accuracy of the Gaussian process as the width grows, with the Gaussian process often ahead.

![[Trained networks approach the neural network Gaussian process as width grows]]

The Gaussian process also assigns a predictive variance to every test point, and that variance tracks the realized error.

![[Neural network Gaussian process uncertainty tracks prediction error]]

The correspondence extends to convolutional networks: [[novak2019bayesian]] derive the Gaussian process of a Bayesian convolutional network with many channels and prove that, without pooling, it is identical to that of a locally connected network, so translation equivariance plays no role in the infinite-channel prior; they also report that SGD-trained finite convolutional networks often approach their Gaussian process as the channel count grows, while a carefully tuned trained network can outperform it.

### What the trained network is

The lazy limit identifies the trained network with a kernel method, and the identification is non-asymptotic: at a width that is a suitable polynomial in the sample size, the prediction of the trained network is within any given accuracy of the kernel regression predictor ([[arora2019exact]], Theorem 3.2).

![[A wide ReLU network trained by gradient flow is the neural tangent kernel regression predictor]]

The distribution over trained networks is also explicit, and it is not the posterior of any probabilistic model ([[lee2019wide]], Section 2.3.1) — a distinction from the prior limit that matters because the two Gaussian processes differ. At finite width the linearization still describes the training: [[lee2019wide]] report agreement between the observed trajectories of fully connected, convolutional and wide residual networks and the closed-form dynamics of their linearization.

![[Finite-width networks follow the dynamics of their linearization]]

### The mean-field account

The mean-field limit explains why overparameterization does not make the dynamics harder: the error of the two-layer convergence theorem depends on the width through $\sqrt{1/m \vee \varepsilon}$ up to a logarithmic factor, and the landscape "remains essentially unchanged as the width grows" ([[mei2018mean]], Section 1.1). It explains how training can reach a global optimum despite non-convexity: the risk is convex in the distribution, and the flow reaches a global minimizer under the conditions of [[A separating particle gradient flow converges to a global minimizer]]. And it accounts for feature selection: in the anisotropic Gaussian example the network must select a relevant subspace out of many equivalent directions, and SGD reaches a near-optimal risk there as well ([[mei2018mean]], Theorem 2).

### Width and the bias-variance trade-off

The limits also speak to the classical bias-variance trade-off. [[neal2019modern]] measure both terms directly in fully connected networks and find that both fall as the width grows, over the widths and tasks studied, contradicting the reading of the trade-off as a strict opposition; their theoretical analysis bounds the variance due to initialization by a quantity that falls with the width.

![[Bias and variance both fall with width in overparameterized networks]]

The finding is empirical and concerns width, not depth; the page of the [[Bias-variance decomposition]] collects it with the decomposition it qualifies.

## Where it stops working

### The kernel regime cannot learn every target

The lazy limit makes the trained network a kernel method, and a fixed kernel is a linear model in its feature space. For inputs uniform on the sphere, [[ghorbani2021linearized]] show that any rotationally invariant kernel method needs a sample size that grows as a power of the dimension to learn a target with a component above a given polynomial degree — and the kernel of a fully connected network with Gaussian initialization is rotationally invariant, so the bound applies to it.

![[Kernel methods need polynomially many samples in the degree of the target]]

The consequence is direct: a two-layer network represents the output of a single neuron exactly with one unit, while any RF or NT model has a non-vanishing population error on that target when its width is a power of the dimension (Section 2.3 of [[ghorbani2021linearized]]). This is a statement about what the kernel regime can learn, not about what trained networks can learn; the target functions that networks learn efficiently but kernel methods cannot are the subject of [[Limitations of the kernel regime]].

### The regime is a choice, and the choice has a price

The second limit is a choice of scaling, not a property of width: [[chizat2019lazy]] show that lazy training "is not specific to over-parameterized neural networks, and is due to a choice of scaling, often implicit" (abstract). For two-layer networks the lazy regime arrives when $m\,\alpha(m) \to \infty$, the scaling $1/\sqrt{m}$ included (Section 1.2; Section 3.1), and the critical scaling $\alpha(m) = 1/m$ does not. The empirical price of the regime is measured in the same paper: convolutional networks trained in the lazy regime lose a large amount of accuracy, and the authors conclude that the successes of these networks are unlikely to be explained by lazy training.

![[Lazy training degrades the accuracy of convolutional networks]]

The scaled models have the same architecture as the accurate ones; the claim is about the regime. The scalings between the two ends — and the scaling that makes every layer learn features — are the subject of [[Lazy and rich regimes]] and of [[Parametrizations and scaling limits]].

### Global convergence is conditional

The mean-field limit solves the dynamics but not unconditionally. The separating-flow theorem assumes that the flow converges and that the initial support separates two spheres; it proves neither convergence nor a rate ([[chizat2018global]], Theorem 3.3). Rotskoff and Vanden-Eijnden's derivation assumes that the limiting distribution converges, and is formal rather than rigorous ([[rotskoff2022trainability]], Section 1).

![[Gradient descent in the mean-field limit reaches the target]]

Mei et al. do not prove global convergence of noiseless SGD in general; their quantitative bound grows exponentially with the time horizon, and noisy SGD needs both noise and weight decay for a unique limit ([[mei2018mean]], Theorem 3 and Section 3.1). Bounds on the distance to the limit that hold at all training times are known if the loss of the limit decays fast enough ([[A finite two-layer network stays close to its mean-field limit at all times when the loss of the limit decays fast enough]]) or if a ridge penalty is strong enough ([[With a strong ridge penalty a two-layer network trained by SGD stays close to its mean-field limit at all times]]).

![[Noisy SGD converges to the regularized risk minimizer in the mean-field limit]]

### Depth beyond two layers

The Wasserstein gradient flow is a two-layer construction. For multilayer networks [[nguyen2023rigorous]] prove that the SGD trajectory stays close to a system of ODEs, one per layer, with a quantitative bound in the smallest width and the step size — but the global convergence results need further assumptions, and the exchangeability argument of the two-layer case is not available.

![[The mean-field limit tracks a multilayer network trained by SGD]]

In a residual network whose blocks are divided by the depth, the width and the depth can grow together, and the limit is again described by a distribution of neurons, one at each depth. The bound of [[chaintron2026infinite]] holds for a fixed number of gradient steps ([[A deep and wide residual network trained for a fixed number of steps follows gradient descent on a Gaussian mean ODE]]); the page [[Infinite-depth limits]] shows it.

### The limits are asymptotic, and finite width is where the interesting behaviour is

None of the three limits gives a rate that is useful at the widths of practice, and each has a finite-width correction that the limit does not see: the kernel moves during training at finite width, the Gaussian process approximation degrades with depth, and the mean-field error bounds carry constants. [[Finite-width corrections]] is the page for the expansions around the limits; [[Infinite-depth limits]] and [[High-dimensional asymptotics]] are the other exactly solvable corners of the theory, in depth and in the ratio of sample size to dimension rather than in width.

## Relation to other ideas

The three limits are the three pages that follow from them: the [[Neural network Gaussian process]] for the prior limit, the [[Neural tangent kernel]] for the lazy limit, the [[Mean-field limit]] for the critical one. The scaling that selects among them is the subject of [[Parametrizations and scaling limits]], and the distinction between a frozen and a moving feature map of [[Lazy and rich regimes]]. The prior limit gives [[Bayesian deep learning]] its tractable deep prior and belongs to [[Kernel methods]] among the kernel machines; the lazy limit is the regime in which the trained network approaches the kernel regression predictor ([[arora2019exact]], Theorem 3.2), and its failures are the subject of [[Limitations of the kernel regime]]. The mean-field limit is a genuinely nonlinear dynamics, in contrast with the linearized lazy scaling ([[nguyen2023rigorous]], Section 1.1); the [[Random features model]] is another contrast, in which the first layer is random and frozen by construction while only the readout is trained, and the mean-field flow is an instance of the geometry of [[Optimal transport and Wasserstein gradient flows]]. The width scalings interact with the number of samples and the dimension in the proportional regime of [[High-dimensional asymptotics]], and the corrections at finite width are the subject of [[Finite-width corrections]].