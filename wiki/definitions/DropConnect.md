---
type: definition
kind: procedure
family: regularizer
summary: "A regularizer that sets each connection of a fully connected layer to zero at random during training, drawing a new mask for every example."
axis: algorithm
source: "[[Wan et al. 2013]]"
locator: "Section 2.2, Equation (3)"
variant-of: "[[Dropout (definition)]]"
penalizes: "the weights of a fully connected layer: each connection is set to zero with probability one minus q during training"
stochastic: yes
review: draft
---

**DropConnect** is the regularizer that multiplies the weight matrix of a fully connected layer by a random binary mask, each connection being kept independently with probability $q$ and set to zero otherwise. With $v$ the input to the layer, $W^{(l)}$ its weight matrix, $M$ the mask and $\varphi$ the activation, the layer computes

$$r = \varphi\bigl((M \odot W^{(l)})\, v\bigr),$$

where $\odot$ is the elementwise product and the entries of $M$ are independent Bernoulli variables that are one with probability $q$. A fresh mask is drawn for each training example, and the source masks the biases as well, including them in the weight matrix with a fixed input of one; in the backward pass the mask is applied to the gradient, so that only the connections that were active in the forward pass are updated. The source calls DropConnect the generalization of [[Dropout (definition)|Dropout]] from the output units of a layer to its connections: Dropout sets a random subset of the outputs of a layer to zero, while DropConnect sets a random subset of the weights to zero, so that each unit receives input from a random subset of the units of the previous layer.

```quote
DropConnect is the generalization of Dropout in which each connection, rather than each output unit, can be dropped with probability $1-p$. DropConnect is similar to Dropout as it introduces dynamic sparsity within the model, but differs in that the sparsity is on the weights $W$, rather than the output vectors of a layer. In other words, the fully connected layer with DropConnect becomes a sparsely connected layer in which the connections are chosen at random during the training stage. [...] For a DropConnect layer, the output is given as:
$r=a((M \odot W)v)$
where $M$ is a binary matrix encoding the connection information and $M_{ij}\sim\mathrm{Bernoulli}(p)$. Each element of the mask $M$ is drawn independently for each example during training, essentially instantiating a different connectivity for each example seen. Additionally, the biases are also masked out during training.
```

> [!notation]
> - $r$ — the output of the DropConnect layer, the activation applied to the masked pre-activation.
> - $v$ — the input to a fully connected layer: the output of the layers below it.
> - $M$ — the binary mask matrix of a DropConnect layer, of the same shape as $W^{(l)}$.
> - $q$ — the probability that a connection is kept.

## Remarks

- The source writes the probability of keeping an element as `p`, which this wiki would read as the number of trainable parameters; this note writes $q$.
- The mask is not fixed during training: a different mask is drawn for every example, and the source says that one mask per mini-batch does not regularize enough in practice (Section 3.1).
- At inference the source does not mask the weights. It matches the mean and the variance of each pre-activation to a Gaussian, draws samples from it, passes them through the activation and averages the results; the paper says this scheme is only an approximation for a multi-layer network (Section 3.2, Algorithm 2).
- The source's generalization bound is linear in the probability of keeping an element, so that it vanishes when nothing is kept and returns the complexity of the standard model when everything is kept (Section 4, Equation (5)).