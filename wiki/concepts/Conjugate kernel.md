---
type: concept
summary: "The kernel of the last hidden layer's features of a randomly initialized network: the kernel of the linear model trained on those features, and the covariance of the network's Gaussian process limit."
home: "[[Feature learning]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> The conjugate kernel of a network is the kernel of its last hidden layer's features at a random initialization: the kernel of the linear model trained on those features, and the covariance of the network's Gaussian process limit.

**Conjugate kernel** is the kernel a fully connected network induces on its inputs through the features of its last hidden layer when its weights are drawn at random. It is also called the neural network Gaussian process (NNGP) kernel, because it is the covariance of the Gaussian process that the network's output converges to as the widths grow. It matters because it is the kernel of the features a random initialization provides: Daniely, Frostig and Singer show that the initial representation of a common random initialization is rich enough to express all the functions of the dual kernel space ([[daniely2016toward]], abstract), and Daniely shows that standard stochastic gradient descent is guaranteed to learn a function competitive with the best function of the conjugate kernel space of the network ([[daniely2017sgd]], abstract); Yang and Salman summarise the division of labour between the conjugate kernel and the neural tangent kernel: "the CK governs the distribution of a randomly initialized neural network and also the properties of training only the last layer of a network, while the NTK governs the dynamics of training (all parameters of) a neural network" ([[yang2019fine]], Section 2).

```figure
id: conjugate-kernel-recursion
title: The conjugate kernel is built by a recursion over the layers of the network
about: The recursion of the conjugate kernel, [[Conjugate kernel (definition)]] and equation (CK) of Yang and Salman (2019), arXiv:1907.10599. The input kernel is the rescaled inner product of the inputs; each hidden layer maps a kernel to the conjugate activation of the activation at that kernel, plus the bias variance; the kernel of the last layer is the conjugate kernel. The diagram draws the recursion for a network of depth three.
frame: 0 .. 12 | 0 .. 8
box: (0.5, 6.4) (3, 7.6) | input kernel *K*⁽¹⁾
box: (4.7, 6.4) (7.3, 7.6) | layer 2 kernel *K*⁽²⁾
box: (8.9, 6.4) (11.5, 7.6) | conjugate kernel *K*⁽ᴸ⁾
box: (0.5, 3.4) (3, 4.6) | layer 1 activation
box: (4.7, 3.4) (7.3, 4.6) | layer 2 activation
box: (8.9, 3.4) (11.5, 4.6) | last-layer activation
arrow: (1.75, 6.4) (1.75, 4.6) | 
arrow: (5.95, 6.4) (5.95, 4.6) | 
arrow: (10.15, 6.4) (10.15, 4.6) | 
arrow: (3, 7) (4.7, 7) | apply activation
arrow: (7.3, 7) (8.9, 7) | conjugate kernel
```

## Intuition

A fully connected network computes a composition of linear maps and activations, and at a random initialization its last hidden layer turns each input $x$ into a feature vector: the activation applied to the pre-activations of that layer. The conjugate kernel is the inner product of these feature vectors between two inputs, averaged over the random weights:

$$K(x, x') = \mathbb{E}\big[\varphi(z^{(L-1)}(x))^\top \varphi(z^{(L-1)}(x'))\big],$$

where $z^{(L-1)}$ are the pre-activations of the last hidden layer. Two ideas make this concrete. First, because the weights are drawn independently and the widths are large, the pre-activations of one layer at the two inputs are jointly Gaussian, with a correlation fixed by the kernel of the layer below; the conjugate kernel is therefore built by a recursion over the layers, each layer applying the activation to a Gaussian pair whose correlation is the previous kernel. Second, a linear model trained on the last hidden layer's features has exactly this kernel: training the network's readout while holding the rest of the network at its initialization is kernel regression with the conjugate kernel. The kernel thus measures how similar two inputs look to the network's features at initialization, before any gradient has been taken.

## The smallest model that shows it

The smallest network that shows the conjugate kernel is a single hidden layer: one linear map into $m$ units, an activation $\varphi$ applied entrywise, and a readout. At a random initialization the pre-activations of that layer at the two inputs form a centred Gaussian pair with variance $\frac{\sigma_w^2}{d}\, x^\top x + \sigma_b^2$ at each input and correlation fixed by it, and the conjugate kernel of the layer is

$$K(x, x') = \sigma_w^2\, \mathbb{E}\big[\varphi(z(x))\,\varphi(z(x'))\big] + \sigma_b^2,$$

where $(z(x), z(x'))$ is that centred Gaussian pair. This is already the whole recursion: each further hidden layer applies the same step to the kernel of the layer below, $\varphi$ acting on a Gaussian pair whose correlation is fixed by the previous kernel. The sources confine their analysis to activations that are either bounded with bounded first and second derivatives or the rectified linear unit ([[daniely2016toward]], before Theorem 2); for the rectified linear unit and the error function the Gaussian expectation has explicit, efficient formulas ([[yang2019fine]], Section 2).

## Formal statement

The kernel itself is a definition, and the three results below are what is known about it: what it is close to at a finite random initialization, what training reaches on it, and how its spectrum orders the modes of the Boolean cube.

![[Conjugate kernel (definition)]]

![[A random initialization's empirical kernel is close to the compositional kernel of the skeleton]]

![[Stochastic gradient descent learns to the accuracy of the conjugate kernel class of the network]]

![[The conjugate kernel's eigenvalues on the Boolean cube decrease across degrees of the same parity]]

## Evidence and limits

The conjugate kernel is the covariance of the Gaussian process that the network's output converges to as the hidden widths tend to infinity ([[yang2019fine]], Section 2); the recursion above is taken in that limit. The Daniely results are about finite networks at a finite replication: the empirical kernel of a random initialization of a network that realizes a computation skeleton enough times is uniformly close to the compositional kernel of the skeleton, for activations bounded with bounded derivatives ([[daniely2016toward]], Theorem 2), and stochastic gradient descent on such a network reaches a step whose expected loss is at most the best loss of a bounded-norm function of the conjugate kernel space, plus an arbitrary accuracy ([[daniely2017sgd]], Theorem 1). Yang and Salman show that on the Boolean cube the eigenvalues of the conjugate kernel decrease across the even and the odd degrees separately ([[yang2019fine]], Theorem 4.1).

The limits are the assumptions these results carry. The closeness results need activations that are bounded with bounded first and second derivatives, which rules out the rectified linear unit; the sources prove separate results for ReLU, and for ReLU the required replication is polynomial without a depth restriction, while for activations that meet [[C-bounded activations with bounded derivatives]] it is polynomial at logarithmic depth ([[daniely2016toward]], after Theorem 5). The guarantee of stochastic gradient descent is on the existence of a step whose expected loss is competitive, not on the last iterate, and the bound on the replication is polynomial for constant-depth skeletons whose maximal degree is polynomial in the input dimension, and also for various log-depth skeletons such as fully connected ones ([[daniely2017sgd]], after the definitions of $\mathcal{C}$ and $\mathcal{C}'$). The spectral bias is weak: the eigenvalues decrease across the degrees of the same parity, but the fraction of the variance of a degree need not decrease with it, and the source's example of a 32-layer error-function network with $\sigma_w^2 = 4$ has all of its nonzero eigenvalues — those of the odd degrees — equal, a white noise on the odd functions ([[yang2019fine]], Section 4).

## Relation to other ideas

The conjugate kernel is the covariance of the [[Neural network Gaussian process (definition)|neural network Gaussian process]], the Gaussian process that an infinitely wide network converges to at initialization; the two names refer to the same recursion. It is one of the two kernels of the infinite-width limit, the other being the [[Neural tangent kernel (definition)|neural tangent kernel]], which is the kernel of the network's linearization in its parameters. The distinction between the two kernels is the one the source draws: "the CK governs the distribution of a randomly initialized neural network and also the properties of training only the last layer of a network, while the NTK governs the dynamics of training (all parameters of) a neural network" ([[yang2019fine]], Section 2). The spectral bias of Yang and Salman is a statement about which modes of the input the conjugate kernel orders: the eigenvalues of the kernel on the cube decrease across the degrees of the same parity, which is the kernel's weak account of the simplicity bias of neural networks.