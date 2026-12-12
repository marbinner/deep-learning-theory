---
type: concept
summary: The scaling of the initialization and the per-layer learning rates with the width in which every layer of a wide network learns features in the infinite-width limit.
aliases: [muP, μP]
home:
  - "[[Feature learning]]"
  - "[[Training dynamics]]"
prerequisites:
  - "[[Lazy and rich regimes]]"
  - "[[Neural tangent kernel]]"
frameworks:
  - "[[Infinite-width limits]]"
models: []
architectures:
  - "[[Multilayer perceptron]]"
explains: []
status: partial
review: draft
---

> [!claim]
> In the maximal update parametrization every layer of a wide multilayer perceptron changes its features by an amount that does not vanish as the width grows, so that the infinite-width limit learns features instead of reducing to a kernel method.

A neural network trained by gradient descent has an infinite-width limit that is simple enough to compute only if its initialization and its learning rates are scaled with the width in the right way. In the [[NTK parameterization|neural tangent parametrization]] the limit is a kernel method: the features at the last hidden layer change by an amount of order $1/\sqrt{m}$ in a network of width $m$, so in the limit they do not change at all, and training is gradient descent on a fixed kernel. The **maximal update parametrization** (μP) is a different scaling, introduced by [[yang2021feature]], in which every layer's update is of order one in the width: the infinite-width limit then learns features. [[yang2021tensor]] show that the parametrization also makes the optimal hyperparameters, and the learning rate above all, approximately independent of the width, which is how it is used in practice: tune a small model, transfer to a large one.

## Intuition

The width enters a network in three places, and the parametrization chooses the scaling of each. The entries of a weight matrix can be multiplied by a power of the width, their initialization variance can be another power, and each layer can be given its own effective learning rate, another power. The forward pass at initialization is kept of order one by the first two: if the width grows, the sum of $m$ terms must be divided by $\sqrt{m}$ to keep its variance fixed, and that is what the usual initialization does.

Training adds a second requirement. The change of the preactivation of a layer after one step is the product of the learning rate, the size of the gradient of that layer and the size of the input to it. In the usual scaling of the learning rate the product vanishes or blows up with the width. If the learning rate is of order one, the output layer, whose weights are of size $1/\sqrt{m}$, changes the logits by an amount that grows with the width. If it is of order $1/m$, the logits stay bounded, but then the features at the last hidden layer change by an amount of order $1/\sqrt{m}$ in a network with at least two hidden layers, which vanishes. The maximal update parametrization gives each layer the learning rate that makes its own contribution of order one: the first layer the largest, the output layer the smallest, and the hidden layers in between.

"Maximal" is the precise part. Among the parametrizations that keep the activations and the logits bounded, μP is the one in which no layer's update can be made larger without the width making it blow up; the next result states this.

## The smallest model that shows it

A network with one hidden layer shows the whole mechanism. Write it as

$$f(x) = W^{(2)} \varphi\bigl(W^{(1)} x\bigr),$$

with $W^{(1)} \in \mathbb{R}^{m \times d}$ and $W^{(2)} \in \mathbb{R}^{1 \times m}$, and train it by stochastic gradient descent on one example $(x, y)$ at a time, with the master learning rate $\eta = 1$. In the maximal update parametrization the first layer is initialized with entries of variance $1/d$ and the output layer with entries of variance $1/m^2$, up to constants that do not involve the width; the learning rate of the first layer is $m$ and that of the output layer $1/m$.

One step changes the two layers by different amounts. The output weights change by $-\chi z^\top / m$, where $z = \varphi(W^{(1)} x)$ is the hidden activation and $\chi$ is the derivative of the loss in the prediction: their gradient is of order one and their learning rate is $1/m$, so the entries of the change are of order $1/m$. The first layer changes by an amount of order one: the gradient with respect to its weights is of order $1/m$, because it carries the factor $W^{(2)}$, but its learning rate is $m$, and the two cancel. The change of the hidden preactivation is therefore of order one, and so is the change of the hidden activation: the features move.

> [!notation]
> - $\chi$ — the derivative of the loss in the prediction: $\chi = \partial \ell(f(x), y) / \partial f(x)$.

In the standard parametrization the same network behaves differently. With a learning rate of order one the logits grow like $m$ after one step, because the updated output weights become correlated with the new hidden activation, so the learning rate must be of order $1/m$. At that rate the change of the hidden activation is of order $1/m^{3/2}$ and vanishes in the limit, and the function evolves by gradient descent on a kernel that does not change: the limit is a kernel method. The two parametrizations differ in the scaling of the initialization and of the learning rates, not in the network.

For one hidden layer the maximal update parametrization is the mean field parametrization up to a rescaling of the parameters that leaves the function unchanged. The interest of the parametrization is that the same property holds for every layer of a deep network, not only for the last hidden layer (Section 5.2).

## Formal statement

The parametrization is a choice of two exponents per layer, one for the weight matrix and one for its initialization, and one exponent for the learning rate of the whole network. The definition below fixes them, and the rest of the section states what they buy.

![[Maximal update parametrization (definition)]]

The general classification is the reason the exponents matter. In a family of parametrizations that are stable and nontrivial, the exponent of the change of the last hidden layer decides whether the parametrization learns features: it does exactly when the exponent is zero.

![[A nontrivial stable abc-parametrization admits feature learning exactly when its exponent is zero]]

The maximal update parametrization is the stable parametrization in which the exponent of every layer, not only the last, is zero. That is what "maximal" means: each weight matrix is updated as much as the width allows without the activations blowing up.

![[In the maximal update parametrization every layer is updated maximally]]

Together the two give the claim of the page: the infinite-width limit of the maximal update parametrization learns features.

![[The maximal update parametrization admits feature learning in the infinite-width limit]]

The contrast with the usual scaling is a theorem as well, not an observation about finite networks.

![[The standard parametrization admits only a learning rate of order one over the width, and then learns no features]]

## Evidence and limits

The theory is about the limit, and the experiments test both the limit and the finite networks that approach it. On Word2Vec and on few-shot learning on [[Omniglot]] by first-order MAML, [[yang2021feature]] compute the infinite-width limit of the parametrization exactly, for a 1-hidden-layer linear MLP, and find that it outperforms the neural tangent kernel limit; the finite-width networks in the same parametrization approach the limit from below as the width grows (Section 9). Those experiments use small architectures, because the computation of the limit grows exponentially with the training time for nonlinear activations and larger depth.

The practical claim is about hyperparameters. [[yang2021tensor]] measure the optimal learning rate of multilayer perceptrons and Transformers across width and find it stable in the maximal update parametrization; the next result is the measurement on CIFAR-10.

![[The optimal learning rate of a wide MLP on CIFAR-10 is stable across width in the maximal update parametrization]]

The same paper derives the parametrization for Adam and for the Transformer, where the attention logits are scaled by $1/d$ rather than $1/\sqrt{d}$, and transfers hyperparameters from a 13M-parameter model to BERT-large and from a 40M-parameter model to a 6.7B GPT-3 model ([[yang2021tensor]], Abstract, Table 3, Definition 4.1). It reports the limits of the transfer as well: hyperparameters that control regularization, such as dropout and weight decay, do not transfer, because the amount of regularization depends on the size of the model and of the data, and the transfer across depth holds only for pre-layernorm Transformers and only above a minimum depth (Section 6.1).

What the theory does not cover is as important as what it does. The classification is proved for multilayer perceptrons trained by stochastic gradient descent with one example per step, at a number of steps that does not grow with the width, and for an activation that is the hyperbolic tangent or a smooth rectifier. The paper argues that the derivation extends to other architectures through the Tensor Programs technique but does not prove the classification for them in the main text (Section 7, Appendix C). The limit is discrete in time and takes only the width to infinity; the depth, the input dimension and the number of samples stay fixed. The paper says the classification is false for a linear activation, and that the standard parametrization does learn features at finite width: the failure is in the limit.

## Relation to other ideas

The parametrization is one point in the space that [[Parametrizations and scaling limits]] describes: the choice of the width scalings decides which limit a network reaches. At one end is the [[NTK parameterization]], whose limit is the [[Neural tangent kernel]] and whose features are frozen; the [[Lazy and rich regimes]] page calls this the lazy regime. The maximal update parametrization is the opposite end, the rich regime extended to every layer, and for one hidden layer it coincides with the mean field parametrization. In the neural tangent parametrization a network can be arbitrarily wide and still be lazy, because the scaling of its initialization and of its learning rate keeps it there.

The technique behind the proofs is the Tensor Programs framework, which computes the infinite-width limit of any computation written as a sequence of matrix multiplications and coordinate-wise nonlinearities. It is what turns the exponents into a classification rather than a collection of examples, and it is why the same computation gives the limit of the parametrization for Word2Vec and for MAML, which are not supervised classification.

The practical use of the parametrization is hyperparameter transfer, which [[yang2021tensor]] demonstrate. The paper proves the classification for multilayer perceptrons trained by stochastic gradient descent; it does not prove it for the architectures in use, where the parametrization is applied (Section 7, Appendix C).
