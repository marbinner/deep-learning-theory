---
type: framework
summary: "A calculus that derives the infinite-width limit of any architecture built from standard operations."
home: "[[Frameworks]]"
prerequisites: ["[[Neural network Gaussian process]]", "[[Gaussian process]]"]
frameworks: ["[[Infinite-width limits]]"]
models: []
architectures: []
review: draft
---

> [!claim]
> A tensor program is a computation written as matrix products and coordinate-wise nonlinearities, and its master theorem says that, as the dimensions grow, every average over them converges almost surely to an expectation under one Gaussian vector whose mean and covariance a recursion over the program computes.

A wide randomly initialized network is a random function, and its infinite-width limit is a statement about the joint distribution of all of its activations at once. [[yang2019tensor]] answers that question once for a whole class of computations instead of one architecture at a time. The computation is written as a **tensor program**: a straight-line sequence of matrix-vector products, linear combinations and coordinatewise nonlinearities, with random matrices and random input vectors. The language of that paper is called [[Netsor program|Netsor]]. A single theorem then computes the limit of any average over the width of a function of the program's vectors: the average converges almost surely to an expectation under one Gaussian vector, whose mean and covariance are computed by a recursion over the program. The recursion is the one that signal propagation already used for multilayer perceptrons ([[lee2018deep]]; [[matthews2018gaussian]]), but the theorem proves it for recurrent networks, convolutions, pooling, normalization layers and attention as well, and it is what extends the layer-by-layer calculation beyond the architectures for which it was proved. [[yang2020tensor]] adds matrix transposes to the language, so that a program can express backpropagation, and obtains the neural tangent kernel of any standard architecture. [[yang2021feature]] and [[yang2021tensor]] use the same technique for the training dynamics of a parametrized network and for the transfer of hyperparameters across scale.

```widget
id: wide-network-output-distribution
caption: The output of a random ReLU network with one hidden layer at a single input, against the Gaussian limit that [[A wide network of any standard architecture converges to a Gaussian process]] states for every standard architecture. The curve is the standard normal density; the area is a simulation of 4000 hidden layers of width $m$, averaged over their normal densities. The variance of the output given its hidden layer has mean one at every width, so the areas approach the curve as the width grows.
```

## The idea

### Why the layer-by-layer argument stops

The classical proof that a wide multilayer perceptron is a Gaussian process is an induction over the layers. Conditioned on the preactivations of layer $l-1$, the weights of layer $l$ are independent Gaussian, so the preactivations of layer $l$ are Gaussian, with a covariance that a law of large numbers sends to a deterministic limit as the width grows (Section 3 of [[yang2019tensor]]). The induction uses the independence of each layer's weights from everything before it.

That independence is what a recurrent network takes away. When the same weight matrix is used at every time step, conditioning on the state at the previous step conditions on the same matrix that produces the next one, and the argument no longer applies. The same difficulty appears with weight sharing of any kind, and with a nonlinearity whose parameters are computed from the network's own activations, as in layer normalization and attention. The source's response is to stop proving the result architecture by architecture: it writes the computation in a language whose rules are few enough to prove one theorem about, and then shows that each architecture is a program in that language (Section 4 and Appendix A of [[yang2019tensor]]).

### Three kinds of variable

A program has variables of three types, and the types record exactly what the limit theorem needs to know. A **G-var** is a vector that the program treats as asymptotically Gaussian. An **H-var** is the image of G-vars under a coordinatewise nonlinearity, and is in general not Gaussian. An **A-var** is a matrix with independent Gaussian entries.

The three rules are the source's (Definition 4.1 of [[yang2019tensor]]), and each is chosen so that the step preserves what the previous ones established. A matrix with independent Gaussian entries multiplied by a vector of entries of order one has entries that are asymptotically Gaussian, by the central limit theorem over the rows of the matrix: that is MatMul, and it produces a G-var from an A-var and an H-var. A real linear combination of Gaussian vectors is Gaussian: that is LinComb. A coordinatewise nonlinearity of Gaussian vectors is not Gaussian, so Nonlin produces an H-var, and an H-var can only enter the next matrix product, not be averaged as if it were Gaussian. The language records the one thing that fails, and the theorem only asserts Gaussianity where the rules have established it.

### Only a mean and a covariance are tracked

[[The Netsor Master Theorem]] is the statement that the joint distribution of all the G-vars is, in the limit, the Gaussian with a mean and a covariance computed by a recursion. It is enough to track a mean for each G-var and a covariance for each pair, because every quantity the theorem computes is an average of a function of the G-vars, and such an average depends on their joint law only through those two moments.

The recursion is the kernel computation of signal propagation, written once (Definition F.5 of [[yang2019tensor]]). For a G-var produced by multiplying an H-var $h$ by an A-var $W$, the covariance with the G-var produced by multiplying $h'$ by the same $W$ is the variance scale of $W$ times the expectation of $\Phi^h \Phi^{h'}$ under the Gaussian vector of the class that $h$ and $h'$ belong to. For a multilayer perceptron this is the recursion

$$K^{(l)}(x,x') = \sigma_w^2\,\mathbb{E}\,\varphi\bigl(z^{(l-1)}\bigr)\varphi\bigl(z'^{(l-1)}\bigr) + \sigma_b^2,$$

with $(z^{(l-1)}, z'^{(l-1)})$ Gaussian with the covariance $K^{(l-1)}$ on the pair of inputs: the same recursion that defines the [[Neural network Gaussian process (definition)|neural network Gaussian process]] ([[lee2018deep]]; [[matthews2018gaussian]]). What the master theorem adds is that the recursion is the limit of the actual empirical averages, for every program the language can express, and not only for a multilayer perceptron.

> [!notation]
> - $z^{(l-1)}$ — the preactivation vector of layer $l-1$ on the input $x$, as a Gaussian vector with covariance $K^{(l-1)}$; $z'^{(l-1)}$ is the same on $x'$.

## Formal statement

The language is defined first, and then the theorem about it.

![[Netsor program]]

The theorem needs the input vectors and the weight matrices to be Gaussian, the nonlinearities to grow slowly enough that their expectations against a Gaussian are finite, and every dimension of the program to grow.

![[The Netsor Master Theorem]]

The conclusion is about averages of arbitrary functions of the G-vars, which is more than the covariance of the output. The output of a program is a tuple of normalized inner products, and applying the theorem to the product of two of them gives the covariance of the limiting Gaussian distribution of the output.

![[The output of a Netsor program converges to a Gaussian with a computable covariance]]

That is the step from a limit theorem to a kernel. For a network, the program is written so that its output is the network's output on a finite set of inputs, and the corollary gives the joint distribution of those outputs.

![[A wide network of any standard architecture converges to a Gaussian process]]

The proof of the master theorem is an induction over the program with two hypotheses that are carried together: that the empirical moments of the G-vars converge, and that a set of H-vars keeps the rank of its limiting covariance. The source shows that the rank condition holds for free when no nonlinearity depends on parameters, which is why the main theorem needs no separate assumption of that kind (Appendix H). The version with parameter-dependent nonlinearities, which is what layer normalization and attention need, assumes the rank condition explicitly (Theorem C.4, Assumption C.3).

## A worked example

The smallest program that shows the recursion is a network with one hidden layer. Write it as

$$f(x) = \frac{1}{\sqrt{m}}\sum_{j=1}^{m} v_j\,\varphi\bigl(w_j^\top x\bigr),$$

with $w_j \in \mathbb{R}^{d}$ the rows of a weight matrix $W$, output weights $v_j$, and entries drawn independently as $W_{ij} \sim \mathcal{N}(0, \sigma_W^2/d)$ and $v_j \sim \mathcal{N}(0, \sigma_v^2)$. The input embedding $u(x) = W x$ is a G-var of dimension $m$; the hidden activation $\varphi(u(x))$ is an H-var; the output is the inner product of the input G-var $v$ with that H-var, divided by $\sqrt{m}$.

For two inputs $x$ and $x'$, the pair of embedding vectors is jointly Gaussian, because each is a linear image of the same Gaussian matrix. Its covariance is

$$\Lambda = \frac{\sigma_W^2}{d}\begin{pmatrix} \lVert x\rVert^2 & x^\top x' \\ x^\top x' & \lVert x'\rVert^2 \end{pmatrix},$$

and the output kernel that [[The output of a Netsor program converges to a Gaussian with a computable covariance]] gives is

$$K(x,x') = \sigma_v^2\,\mathbb{E}_{(\zeta,\zeta')\sim\mathcal{N}(0,\Lambda)}\,\varphi(\zeta)\,\varphi(\zeta').$$

This is the one-hidden-layer neural network Gaussian process of [[lee2018deep]] and [[matthews2018gaussian]], derived here as the corollary of a theorem about programs rather than by an induction over layers. The same three lines of calculation apply to a network whose weight matrix is reused, which is where the induction over layers fails. A simple recurrent network is the program

$$u^t = W s^{t-1} + U x^t + b, \qquad s^t = \varphi(u^t), \qquad v^\top s^t/\sqrt{m} \text{ is the output at time } t,$$

with one matrix $W$ at every time step and an input embedding $U x^t$ at each. Each time step contributes three G-vars — the input embedding $U x^t$, the product $W s^{t-1}$ and the preactivation $u^t$ — and one H-var, the state $s^t$ (Netsor program 2 of [[yang2019tensor]]). The recursion of the master theorem gives the covariance of all of them at once: the covariance of $u^t$ with $u^r$ is the variance scale of $W$ times the expectation of $\varphi(s^{t-1})\varphi(s^{r-1})$ under the Gaussian pair of the previous step, plus the covariance of the two input embeddings, which is the variance scale of $U$ times $(x^t)^\top x^r/m$, plus the variance of the bias $\sigma_b^2$ (Lemma B.6 and Eq. 10), so that each pair of times is a $2 \times 2$ Gaussian problem. The source computes this kernel for a simple recurrent network and compares it with simulations (Section B.2, Figure 2).

> [!notation]
> - $\Lambda$ — the covariance matrix of the pair of input embeddings $(u(x), u(x'))$.
> - $\zeta$ — one of the two Gaussian values of a hidden activation, jointly normal with covariance $\Lambda$; $\zeta'$ is the other.
> - $s^t$ — its state, the activation vector at time $t$.
> - $U$ — the matrix that embeds the input at each time step.

The experiment is a check of the limit rather than a proof of it. With 1000 neurons and the GloVe embeddings of two sentences, the network outputs 16 scalars, and their empirical covariance over random initializations concentrates around the covariance that the recursion gives, with an entrywise standard deviation an order of magnitude smaller than the values themselves; the figure also plots the joint distribution of two of the scalars against the Gaussian the recursion predicts (Figure 2 of [[yang2019tensor]]). Across widths from $2^5$ to $2^{13}$, the relative Frobenius distance of the empirical kernel from the limit falls like $1/\sqrt{m}$ (Figure 3 of the same paper).

## What it has explained

### Gaussian processes of any standard architecture

The first thing the framework explains is the scope of the neural network-Gaussian process correspondence. The corollary covers every composition of multilayer perceptrons, recurrent networks, convolutions, pooling, skip connections and batch normalization with controlled nonlinearities, and layer normalization and attention when their nonlinearities are parameter-controlled and Assumption C.3 holds ([[yang2019tensor]], Corollary 5.6, Appendix A). The source says that before it each new architecture warranted its own Gaussian process paper, and that recurrent networks could be repaired only ad hoc by a Gaussian conditioning technique (Section 1, Section 3). The source computes the kernels of a simple recurrent network, a gated recurrent unit, a transformer and a batch-normalized ReLU network, and releases implementations of all four (Section 1, Appendices B and D).

### Neural tangent kernels of any architecture

The second is the tangent kernel. The forward pass alone is not enough for training, because the gradient of the output with respect to a weight involves the transpose of a weight matrix. [[yang2020tensor]] adds the multiplication by a transposed matrix to the rules, which lets a program express the backward pass as well as the forward one, and proves the master theorem for the resulting language. The tangent kernel is then a sum over the matrix multiplications of the network of products of limiting inner products of forward and backward vectors, and it converges almost surely to a deterministic kernel.

![[The neural tangent kernel of any standard architecture converges to a deterministic limit]]

The condition that makes the calculation valid is a condition on the output layer: it is sampled independently and with mean zero, and the rest of the network does not use it. The source calls this the Simple GIA Check, and shows that it is what justifies the gradient independence assumption, the heuristic that a weight matrix in backpropagation may be treated as independent of the same matrix in the forward pass ([[yang2020tensor]], Section 5). It also gives a program in which the condition fails and the calculation under gradient independence is wrong (Section 6.3).

### Training dynamics and feature learning

The third is the training trajectory. The same technique, applied to the whole computation of training rather than to the forward pass alone, derives the infinite-width limit of a network in any abc-parametrization and decides which parametrizations learn features ([[yang2021feature]]). That classification is the subject of [[Maximal update parametrization]] and of [[A stable nontrivial parametrization of an MLP reaches either a feature-learning limit or a kernel limit]]: a stable nontrivial parametrization either admits feature learning or is in the kernel regime, and which one it is depends on the exponent of the width in the change of the last hidden layer. The source derives the limit of the whole training computation for any abc-parametrization by the tensor programs technique, which is what lets a family of scalings be classified at once (Section 3.2, Section 7).

### Hyperparameter transfer

The fourth is practical. In the maximal update parametrization, the optimal learning rate and several other hyperparameters stay approximately constant as the width grows, so that they can be tuned on a small model and transferred to a large one ([[yang2021tensor]]). The source transfers from a 13M-parameter model to BERT-large and from a 40M-parameter model to a 6.7B GPT-3 model, and reports which hyperparameters do not transfer, such as those that control regularization (Abstract, Table 1, Section 6.1). The paper's argument is that a network in the maximal update parametrization has a well-defined infinite-width limit while one in the standard parametrization does not, and it argues in Appendix J that this is what allows hyperparameters to transfer (Section 2, Appendix J).

## Relation to other ideas

The framework sits inside [[Infinite-width limits]], and it is the tool that computes two of the three limits on that page. The prior limit is the Gaussian process at initialization, and the corollary of the master theorem gives it for any standard architecture. The lazy limit is the neural tangent kernel, and the transposed language gives its limit for any standard architecture. The third limit, in which the features move, is not a Gaussian limit of the forward pass; the tensor programs technique reaches a feature-learning limit by putting the training computation into the program, which is what [[yang2021feature]] does for the maximal update parametrization (Section 6).

[[Neural network Gaussian process]] is the special case of the prior limit for a fully connected network, and its recursion is the recursion of the master theorem written for that architecture. [[Neural tangent kernel]] is the special case of the kernel limit for a network in the NTK parameterization, and its derivation for a multilayer perceptron is the calculation that [[yang2020tensor]] generalizes. [[Dynamical mean-field theory]] is a different reduction of a wide network: it follows a single unit driven by kernels that are averages over the population, and it is applied to the training trajectory at a fixed feature-learning strength. The tensor programs technique instead derives the limit of the whole computation from the rules of the program: the forward pass is the Gaussian vector of the master theorem, and in a feature-learning parametrization the network output at every training step becomes a deterministic function of the input as the width grows (Theorem 5.4 of [[yang2019tensor]]; Section 3 of [[yang2021feature]]).

## Where it stops working

The limit is a limit in the dimensions of the program. The program is fixed while its dimensions grow: its depth, the input dimension of the network (Section 4 of [[yang2019tensor]]) and the finite set of inputs stay fixed, and because the program is fixed the theorem says nothing about a network whose depth grows with its width (Assumption F.3, Theorem F.4). The finite-width network is not the limit: the source's simulations show deviations of order $1/\sqrt{\text{width}}$ around it, which is the order that a central limit theorem suggests, not a bound (Figure 3 of [[yang2019tensor]]).

The language has to be able to express the computation. Netsor has no matrix transpose, so it expresses a forward pass and not a backward one; the transposed language of [[yang2020tensor]] is needed for the tangent kernel, and even there the program must be BP-like for the master theorem to hold, a condition that the source shows is necessary (Remark 7.4). Layer normalization and attention need the parameter-dependent nonlinearities of Netsor$^{+}$, and the theorem for them assumes rank stability of the limiting covariances (Theorem C.4, Assumption C.3).

The recursion can be computed, but not always cheaply. For a multilayer perceptron it is a two-dimensional integral per layer; for a recurrent network it is an integral per pair of time steps; and for the training trajectory of a nonlinear network the source of [[yang2021feature]] reports that the computation grows exponentially with the training time (Section 8). The framework gives the limit, not an algorithm that always evaluates it.

What the limit is a limit of matters. The Gaussian process is the network at initialization, and the tangent kernel is a kernel method; neither is the trained network. On Word2Vec and on few-shot learning on [[Omniglot]], the feature-learning limit that [[yang2021feature]] computes outperforms the neural tangent kernel limit, the finite-width networks approach the feature-learning limit from below as the width grows, and the source says that the Gaussian process and tangent kernel limits are inadequate for those tasks (Abstract, Section 9).
