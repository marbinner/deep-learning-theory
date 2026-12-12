---
type: definition
kind: procedure
family: regularizer
summary: "A data augmentation that applies mixup to the hidden representations of two training examples at a randomly chosen layer of the network, mixing their representations and their one-hot labels with the same weight."
axis: objective
source: "[[verma2019manifold]]"
locator: "Section 2, the five steps of Manifold Mixup and Equation (1)"
variant-of: "[[Mixup]]"
built-from: ["[[Mixup]]"]
penalizes: "The hidden representations at the mixing layer and their labels: at a layer drawn at random from a set of eligible layers, the representation of each example is replaced by a convex combination of the representations of two examples drawn at random from the minibatch, and the one-hot labels by the same convex combination."
stochastic: yes
review: draft
---

**Manifold mixup** trains a network on a mixup taken at a layer drawn at random from a set of eligible layers, which may include the input layer. Write the network as $\psi_k \circ g_k$, where $g_k$ maps the input to the representation at layer $k$ and $\psi_k$ maps that representation to the output, and let $\mathcal{S}$ be the set of eligible layers, which may include the input layer. A pair of examples $(x, y)$ and $(x', y')$ is drawn from the data distribution $\mathcal{D}$, one layer $k$ is drawn from $\mathcal{S}$, and both are processed to layer $k$ as usual; there the [[Mixup]] of [[zhang2018mixup]] is applied to the representations and to the one-hot labels with the same mixing weight $r$:

$$\tilde h = r\, g_k(x) + (1-r)\, g_k(x'), \qquad \tilde y = r\, y + (1-r)\, y',$$

where $\tilde h$ is the mixed representation at layer $k$, $y$ and $y'$ are the one-hot labels of the two examples, and $r$ is drawn from the beta distribution $\mathrm{Beta}(\alpha,\alpha)$, so that the mixed label keeps the two classes in the proportion in which $\tilde h$ mixes the two representations. The mixed pair is carried from layer $k$ to the output, and the loss on it updates every parameter of the network, the layers before layer $k$ included. Written as one objective, the procedure minimizes

$$\mathbb{E}_{(x,y) \sim \mathcal{D}}\, \mathbb{E}_{(x',y') \sim \mathcal{D}}\, \mathbb{E}_{r \sim \mathrm{Beta}(\alpha,\alpha)}\, \mathbb{E}_{k \sim \mathcal{S}}\; \ell\bigl(\psi_k(\tilde h), \tilde y\bigr),$$

where $\ell$ is the loss of one mixed example. When $\mathcal{S}$ is the set of the input layer alone, Manifold mixup reduces to mixup itself, which mixes the inputs $x$ and $x'$; the eligible layers in the experiments of the source are the input layer and the outputs of the first and second residual blocks of a PreActResNet, chosen uniformly at random (Appendix C).

```quote
Consider training a deep neural network $f(x)=f_{k}(g_{k}(x))$, where $g_{k}$ denotes the part of the neural network mapping the input data to the hidden representation at layer $k$, and $f_{k}$ denotes the part mapping such hidden representation to the output $f(x)$.
Training $f$ using Manifold Mixup is performed in five steps.
First, we select a random layer $k$ from a set of eligible layers $\mathcal{S}$ in the neural network. This set may include the input layer $g_{0}(x)$.
Second, we process two random data minibatches $(x,y)$ and $(x^{\prime},y^{\prime})$ as usual, until reaching layer $k$.
This provides us with two intermediate minibatches $(g_{k}(x),y)$ and $(g_{k}(x^{\prime}),y^{\prime})$.
Third, we perform Input Mixup (Zhang et al., 2018) on these intermediate minibatches.
This produces the mixed minibatch:

$$(\tilde{g}_{k},\tilde{y}):=(\text{Mix}_{\lambda}(g_{k}(x),g_{k}(x^{\prime})),\text{Mix}_{\lambda}(y,y^{\prime})),$$

where $\text{Mix}_{\lambda}(a,b)=\lambda\cdot a+(1-\lambda)\cdot b$.
Here, $(y,y^{\prime})$ are one-hot labels, and the mixing coefficient $\lambda\sim\text{Beta}(\alpha,\alpha)$ as proposed in mixup (Zhang et al., 2018).
[...]
Fourth, we continue the forward pass in the network from layer $k$ until the output using the mixed minibatch $(\tilde{g}_{k},\tilde{y})$.
Fifth, this output is used to compute the loss value and gradients that update all the parameters of the neural network.

[...]
In the case where $\mathcal{S}=\{0\}$, Manifold Mixup reduces to the original mixup algorithm of Zhang et al. (2018).
```

> [!notation]
> - $g_k$ — the part of the network that maps the input to the hidden representation at layer $k$; the source writes it `g_{k}`.
> - $\psi_k$ — the part of the network that maps the representation at layer $k$ to the output; the source writes it `f_{k}`.
> - $\mathcal{S}$ — the set of eligible layers at which the mixup is taken; the source writes it `\mathcal{S}`.
> - $\tilde h$ — the mixed representation at layer $k$: the convex combination of the two representations $g_k(x)$ and $g_k(x')$.
> - $\tilde y$ — the mixed label: the same convex combination of the two one-hot labels.
> - $r$ — the mixing weight, drawn from the beta distribution; the source writes it `λ`.
> - $\alpha$ — the parameter of the beta distribution from which the mixing weight is drawn.
> - $\mathrm{Beta}(\alpha,\alpha)$ — the beta distribution on the interval from $0$ to $1$ with both parameters equal to $\alpha$.

## Remarks

- The source writes the mixing weight as `λ` and splits the network into `f_{k}` and `g_{k}`; this note writes $r$ for the weight, because $\lambda$ is the wiki's symbol for the strength of a penalty, and $\psi_k$ for the part of the network after layer $k$, because `f_{k}` is the wiki's symbol for the network function.
- The source samples one $(k, \lambda)$ per minibatch rather than per example, and mixes a minibatch with a shuffled copy of itself, as input mixup does (Section 2).
- Gradients are backpropagated through the whole computational graph, including the layers before the mixing layer; the source reports that zeroing the gradient updates after the mixing layer gives a worse test error than Manifold mixup and that mixing changes the representations of the layers before and after it (Sections 2, 4 and 5.1).
- [[Mixup]] is the special case $\mathcal{S} = \{0\}$, mixup at the input layer; the paper reports that mixing at layers drawn at random gives lower test error and lower test negative log-likelihood than input mixup on CIFAR-10, CIFAR-100 and SVHN (Section 5.1).
- Section 3.1 of the source proves, in an idealized setting where the loss is minimized over both the map from input to representation and the map from representation to output, that if the representation space (written `\mathcal{H}` in the source) has a dimension at least one less than the number of classes (written `d` in the source) the loss is zero and the optimal map from representation to output is linear, and that when its dimension is greater than one less than the number of classes the representations of the training points lie on a subspace whose dimension is the dimension of the representation space plus one minus the number of classes (written `\dim(\mathcal{H}) - d + 1` in the source); Section 3.3 reads this flattening as making a representation sampled inside the convex hull spanned by the data more likely to be predicted with lower confidence (higher entropy).
