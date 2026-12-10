---
type: foundation
summary: "A distribution over functions fixed by a mean and a covariance kernel: the exact posterior of regression with it, and the limit that wide networks with Gaussian weights converge to."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> A Gaussian process is a distribution over functions fixed by a mean function and a covariance kernel alone; regression with one is exact and costs one matrix inverse, and the prior of a wide fully connected network with Gaussian weights converges to one as its widths grow.

A **Gaussian process** is a distribution over functions: a random function whose every finite collection of values is jointly normal. It is the object that the rest of this wiki meets in three places. It is the prior of [[Bayesian deep learning]] that is linear in its parameters, whose posterior is closed form and exact. It is the limit of the prior of a wide fully connected network with Gaussian weights, the [[neural network Gaussian process]], which [[lee2018deep]] derive and [[matthews2018gaussian]] prove. And it is the function-space counterpart of the [[neural tangent kernel]]: [[jacot2018neural]] show that the limiting neural tangent kernel is built, layer by layer, from the covariance of the Gaussian process at initialization together with the covariance of the activation derivatives (Theorem 1). The page states the object once, gives the regression formula that every page with a Gaussian prior uses, and says where each is used.

## Definition

A Gaussian process is fixed by two functions and nothing else: where the functions are on average, and how strongly their values at two inputs move together. [[lee2018deep]] review the single-hidden-layer correspondence in Section 2.2, in terms of finite collections of values, and show there that the outputs of a one-hidden-layer network reach a Gaussian process as its width grows.

![[Gaussian process]]

Two consequences of the definition carry the rest of the wiki. The first is that the convergence of the finite-dimensional distributions is enough to answer questions about finite events, which [[matthews2018gaussian]] say in Section 2.2, since many uses of Gaussian processes in machine learning can be expressed in terms of finite-dimensional multivariate normal distributions: the values at $n$ training inputs and one test input are jointly normal, so the posterior at the test input is normal and is computed from the kernel matrix alone. The second is that the architecture and the initialization fix the kernel: [[lee2018deep]] write that the shape and properties of a deep network kernel are purely determined by the hyperparameters of the deep neural network, by the deterministic recursion of Equation (5), which is how the [[Neural network Gaussian process (definition)|neural network Gaussian process]] gets its kernel.

## Facts used in this wiki

**Regression with a Gaussian process prior is exact and closed form.** With a centred Gaussian process prior and Gaussian label noise, the posterior at a test input is normal: its mean is a linear function of the training labels, and its variance does not depend on the labels at all. [[lee2018deep]] review this in Section 2.4: it is ordinary Gaussian process regression, and it is the exact Bayesian inference that the Gaussian process of an infinite-width network performs.

![[Gaussian process regression (definition)]]

The posterior mean is a linear function of the training labels, and the posterior variance is set by the kernel and the training inputs alone. In the experiments of [[lee2018deep]] the variance that the [[Neural network Gaussian process (definition)|neural network Gaussian process]] assigns to a test point is highly correlated with the realized squared error of its prediction there.

![[Neural network Gaussian process uncertainty tracks prediction error]]

**The prior of a wide network with Gaussian weights is a Gaussian process.** [[matthews2018gaussian]] prove that the output of a fully connected network with Gaussian weights and biases converges in distribution to a Gaussian process as the widths of all hidden layers grow together, with the covariance of the [[Neural network Gaussian process (definition)|neural network Gaussian process]] recursion.

![[Wide fully connected networks converge to a Gaussian process]]

The theorem is about the distribution at initialization and over a countable set of inputs; it says nothing about a trained network. [[lee2018deep]] give the same correspondence by a sequential argument, taking the widths to infinity one layer at a time, and report in Section 4 that whether gradient-based training approximates Bayesian inference is left open.

## Where it is used

- [[Bayesian deep learning]] uses the Gaussian process as the exact case of its posterior: its closed-form predictive is Gaussian process regression, which [[lee2018deep]] give in Section 2.4 as exact Bayesian training of the network.
- The [[neural network Gaussian process]] is a Gaussian process, and its recursion computes the kernel from the architecture and the initialization; [[Trained networks approach the neural network Gaussian process as width grows]] is the measurement that a trained finite network approaches it.
- The [[neural tangent kernel]] framework compares the two kernels of the infinite-width limit: the Gaussian process covariance of the output at initialization, and the kernel that governs the evolution of the output under gradient descent. [[jacot2018neural]] prove that the limiting neural tangent kernel obeys a recursion in which each layer adds the product of the previous kernel with the covariance of the activation derivatives, plus the Gaussian process covariance of that layer (Theorem 1, with Remark 4 on what the two summands represent).
- [[Kernel methods]] and [[Reproducing kernel Hilbert spaces]] take the kernel as their object, and [[lee2018deep]] use the correspondence to turn the prior of a network into exact Bayesian regression, without training.