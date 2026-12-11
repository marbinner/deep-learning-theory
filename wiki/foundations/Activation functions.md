---
type: foundation
aliases: [Activation function, Non-linearity, Non-linearities]
summary: "The activation function of a layer, the families used in practice, and the properties the theorems of this wiki ask of it: what it may be, what it must not be, and how it moves the moments of a layer."
home: "[[Foundations]]"
prerequisites: ["[[Supervised learning setup]]", "[[Homogeneous networks]]"]
review: draft
---

> [!claim]
> The activation $\varphi$ is the only non-linear part of a network, and the theorems of this wiki hold or fail with its properties. For a continuous activation, a non-polynomial one makes the one-hidden-layer networks dense in the continuous functions on the unit cube and a polynomial one does not; a linear envelope on the activation is what makes the output of an infinitely wide network converge to a Gaussian process; and the scaled exponential linear unit, at the two constants that put the fixed point of the layer-to-layer map at zero mean and unit variance and with the weight moments its theorems allow, has a stable and attracting fixed point and bounds the variance from above and from below, so that its authors say neither exploding nor vanishing gradients are possible and that it has the same effect as batch normalization.

The **activation function** is the map $\varphi$ that a layer applies to its own net input before it hands the result on. In this wiki's notation the network is

$$f(x; \theta) = W^{(L)} \varphi\bigl( W^{(L-1)} \cdots \varphi\bigl( W^{(1)} x + b^{(1)} \bigr) \cdots + b^{(L-1)} \bigr) + b^{(L)},$$

with $W^{(l)}$ and $b^{(l)}$ the weights and the biases of layer $l$, and $\varphi$ acts on a vector one entry at a time. Without it a network is a composition of affine maps and is one, however deep. What a network can compute, and what its training does to it, therefore rests on this one function of one real variable, which is why the theorems of this wiki name its properties instead of naming an activation.

The conditions are notes of their own, one per property, each restricting the `architecture` part of the setup, so that a theorem can say exactly which one it needs. This page says which is which and which of them the statements it shows rest on.

## Definition

The activation is a function $\varphi : \mathbb{R} \to \mathbb{R}$, applied to each entry of a vector. Four families cover the activations that are used, and the fifth is a fact about how they are chosen.

- **Piecewise linear and positively homogeneous.** The [[ReLU|rectified linear unit]] $\varphi(u) = \max\{0, u\}$ and its leaky version, which has a fixed slope below zero and $1$ above. Both scale with their argument: multiplying it by a positive number multiplies the output by that same number. Applied to every layer with no biases this is what makes a network a [[Homogeneous network]], which is where the order of homogeneity is defined; [[Implicit bias of homogeneous networks]] states what it does to a trained network. The rectified linear unit is continuous, non-polynomial, Lipschitz continuous as [[Lipschitz continuous activation]] records, and has a linear envelope.
- **Sigmoidal and bounded.** The [[Logistic sigmoid|logistic function]] and the hyperbolic tangent, and bounded measurable versions of either. Each is bounded, and a continuous one has a limit at each end; the logistic function is [[Continuous sigmoidal activation|sigmoidal]], with limit $0$ at minus infinity and $1$ at plus infinity, and the hyperbolic tangent becomes so after an affine change of its output. A bounded activation is also bounded above and below, so it has a linear envelope, and scaling its argument does not scale its output, so a network of bounded units with no biases is not homogeneous.
- **Not piecewise linear and not bounded above.** The [[GELU|Gaussian error linear unit]], the [[ELU|exponential linear unit]], and the scaled exponential linear unit of the section below. The scaled one is the unit whose formula this page cites: it tends to a finite value below and is linear above, so it is bounded below but not above and has a linear envelope, and [[matthews2018gaussian]] names the ELU and the SeLU among the nonlinearities with the property. The Gaussian error linear unit is Lipschitz continuous as [[Lipschitz continuous activation]] records.
- **Threshold.** The step function, which is $1$ at zero and above and $0$ below: the activation of a [[Threshold network (definition)]]. It is bounded and discontinuous at one point, so it is not continuous and none of the density theorems below covers it; the depth-separation results that [[Universal activation]] serves are the ones it meets.
- **Chosen, or learned.** Nothing forces $\varphi$ to be fixed in advance: a network may carry parameters inside its activation, and each theorem below then applies at each value of those parameters. This page states no result about learned activations.

The properties that the statements of this wiki ask of an activation are conditions on the architecture, written once as assumption notes. The ones the pages of this wiki use are these.

| Condition | What it says | Where it is used |
|---|---|---|
| [[Continuous activation]] | $\varphi$ is continuous | the density theorems below |
| [[Non-polynomial activation]] | $\varphi$ is not a polynomial | the same, and its other direction |
| [[Continuous sigmoidal activation]] | continuous, with limit $0$ at minus infinity and $1$ at plus infinity | the first density theorem |
| [[Bounded measurable sigmoidal activation]] | the same two limits, bounded and measurable, with no continuity | the bound at a finite Barron norm |
| [[Smooth non-polynomial activation]] | infinitely differentiable and not a polynomial | the bound on the number of units a smooth target needs |
| [[Activation with a linear envelope]] | $\lvert\varphi(u)\rvert \le c + c'\lvert u\rvert$ | the infinite-width limit |
| [[Lipschitz continuous activation]] | $\varphi$ is Lipschitz continuous | the results that need a bound on the derivative |
| [[Polynomial activation]] | $\varphi$ is a polynomial | the negative density theorem |
| [[Universal activation]] | a one-dimensional Lipschitz function is approximated by such units, with a number of units of order the interval times the Lipschitz constant over the accuracy | the depth-separation theorems |
| [[Polynomially bounded measurable activation]] | measurable and bounded by a constant plus a constant times a power of the argument | the same, where a Fourier transform is taken |

Two of these imply others and the rest are independent. [[Continuous sigmoidal activation]] and [[Polynomial activation]] each imply [[Continuous activation]], and [[Continuous sigmoidal activation]] also implies [[Bounded measurable sigmoidal activation]]; [[Polynomial activation]] is the negation of [[Non-polynomial activation]], so the two cannot both hold. The others say nothing about one another: a bounded activation has a linear envelope and need not be smooth, a smooth activation need not have one, and a Lipschitz activation may be a polynomial.

## Facts used in this wiki

**What an activation may be for a one-hidden-layer network to be dense.** The first of the three density theorems assumes the activation is continuous and sigmoidal. It is the earliest of the three and its hypotheses are the strongest.

![[Single-hidden-layer networks with a continuous sigmoidal activation approximate every continuous function on the unit cube]]

The second keeps only continuity and drops the sigmoid; the third says that what is left is exactly the right condition. The three together are a characterization: for a continuous activation, the one-hidden-layer networks are dense in the continuous functions on the unit cube if and only if the activation is not a polynomial.

![[A non-polynomial activation makes a single hidden layer a universal approximator]]

![[A polynomial activation prevents a single hidden layer from being a universal approximator]]

All three are statements about the closure of the set of networks: none bounds the width, gives a rate, or says that training finds the weights. A threshold activation is not covered by any of them, since it is not continuous; the density theorems of [[Universal approximation theorem]] assume a continuous activation, and the quantitative versions that follow them name the activation they are about.

**What an activation may be for the output of an infinitely wide network to have a limit.** An infinite-width limit is a statement about the distribution of a layer's pre-activations, and it needs the activation not to grow faster than linearly: an activation that grows faster can make the sums heavy-tailed, and then no central limit theorem applies.

![[Activation with a linear envelope]]

![[Wide fully connected networks converge to a Gaussian process]]

The source of the second calls the property the linear envelope property and names the sigmoid, the rectified linear unit, the exponential linear unit and the scaled exponential linear unit as having it, while an exponential non-linearity does not. A Gaussian process limit is a statement at initialization about the distribution of the output of a random network; it is not a statement about training a finite network, and the difference is the subject of [[Limitations of the kernel regime]].

**How an activation moves the moments of a layer.** The last three statements of this page are about the mean and the variance of the activations of one layer and of the layer above it, and they are the reason one activation is chosen for depth. The mean and the variance of a layer's activations are $\mu$ and $\nu$, and those of the layer above it are $\tilde\mu$ and $\tilde\nu$; the map from one pair to the other through the activation is the layer-to-layer map.

![[Self-normalizing feed-forward network]]

The activation that does it is the scaled exponential linear unit, [[SELU]], [[Self-normalizing network activation]]: the exponential linear unit multiplied by a constant above one, which the source does to give its positive branch a slope larger than one, and whose branch below zero is exponential and tends to a saturation value a second constant sets. Its two constants are fixed by asking that the fixed point of the map be zero mean and unit variance, which gives $\alpha_{\mathrm{01}} \approx 1.6733$ and $\lambda_{\mathrm{01}} \approx 1.0507$.

![[A self-normalizing network has an attracting fixed point]]

The source says what it cannot guarantee, that the mean and the variance stay inside the domain of the map, and bounds the variance outside it, from above and from below. Together with the theorem above, those are its claim that for this activation neither exploding nor vanishing gradients are possible.

![[A scaled exponential linear unit bounds the variance of a layer from above]]

![[A scaled exponential linear unit bounds the variance of a layer from below]]

The same source states what an activation must have for this to work: negative and positive values to control the mean, a region where the derivative approaches zero to dampen a variance that is too large, a slope above one to raise one that is too small, and a continuous curve, so that the damping and the increase meet at a fixed point. It says that it cannot derive an SNN from rectified linear units, leaky rectified linear units, sigmoid units or hyperbolic tangent units. Its initialization draws Gaussian weights of mean zero and variance $1/n$, so that the two weight moments are zero and one in expectation, where the fixed point of the map above is.

**A property of the activation is a property of the network.** Each fact above reads the same way in reverse: a theorem that assumes a non-polynomial activation says something about networks with that activation and nothing about networks with another, and a network with bias terms is not homogeneous whatever its activation. [[Homogeneous networks]] states the network-level property, and the activation-level one it needs is that $\varphi$ scale with its argument, which the rectified linear unit and its leaky version do and the sigmoid does not.

## Where it is used

- [[Universal approximation theorem]] is the article on what the three density theorems above say, with the quantitative versions that follow them.
- [[Homogeneous networks]] takes the scaling of the rectified linear unit as given and states what it does to the parameters of a trained network.
- The architecture pages state the function class a network computes, in which the activation is one of its two ingredients, and each names the conditions on it that its theorems need.
- [[Neural network Gaussian process]] is the limit that the linear envelope condition gives, layer by layer.
- [[Spectral bias]] is a statement about what a network with a given activation learns first, and its theorems name the activation they are about.
- The planned page [[Vanishing and exploding gradients]] is where the moment map above belongs on the optimization side: the three statements of this page are a proof about one activation, and the general question is what an initialization and an activation do to the scale of a layer's activations in a random deep network.