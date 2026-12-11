---
type: definition
kind: procedure
family: regularizer
summary: "Sets each unit to zero at random during training."
axis: algorithm
source: "[[hinton2012improving]]"
locator: "Introduction"
penalizes: "the co-adaptations of the units: each training case trains a different thinned sub-network, so no unit can rely on any particular other unit"
stochastic: yes
review: draft
---

**Dropout** trains a network by sampling a thinned sub-network at every training case. Let $\mu$ be the probability of retaining a unit and $r^{(l)}$ a vector of independent Bernoulli($\mu$) random variables, one per unit of layer $l$, with $w^{(l)}_j$ the weight vector of unit $j$ of layer $l$ and $\varphi$ the activation function. The forward pass of a dropout network at training time is

$$\tilde{h}^{(l)} = r^{(l)} \odot h^{(l)}, \qquad h^{(l+1)}_j = \varphi\Bigl(w^{(l+1)\top}_j \tilde{h}^{(l)} + b^{(l+1)}_j\Bigr),$$

where $\odot$ is the elementwise product, $h^{(l)}$ the outputs of layer $l$ before the mask, $b^{(l)}$ the bias vector of layer $l$, and the forward and backward propagation run on the thinned network only. At test time no unit is dropped and the outgoing weights of every unit are multiplied by $\mu$, which keeps the expected output of every hidden unit under the training-time distribution equal to its test-time output. A network with $n$ units is thereby seen as a collection of $2^n$ thinned networks that share weights, trained one sample per case.

```quote
On each presentation of each training case, each hidden unit is randomly omitted from the network with a probability of 0.5, so a hidden unit cannot rely on other hidden units being present. [...] At test time, we use the “mean network” that contains all of the hidden units but with their outgoing weights halved to compensate for the fact that twice as many of them are active.
```

> [!notation]
> - $\mu$ — the probability that a unit is retained at training time; the source omits each unit with a probability of 0.5, so its retention probability is $0.5$.
> - $r^{(l)}$ — the vector of independent Bernoulli($\mu$) masks of layer $l$ at one training case.
> - $h^{(l)}$ — the outputs of layer $l$, the activations the next layer is computed from; $\tilde{h}^{(l)}$ the same outputs with the masks applied.

## Remarks

- The wiki files dropout on the `algorithm` part of the setup, as [[Note types and properties]] says: it is applied to the activations during a pass and changes neither the layers' parameters nor the loss. The catalogue lists it as a regularizer, whose members are penalties and perturbations added to training; the perturbation here is to the activations, and the two existing conditions on it, [[Dropout in every layer]] and [[Dropout on the activations]], are filed on the algorithm and the architecture.
- The source writes the retention probability as a probability of omission of 0.5 and does not give the procedure a symbol; the mean-field analyses of [[schoenholz2017deep]] write the same probability with a different letter and rescale the surviving activations by its inverse, which is the same procedure with the scaling moved from the test-time weights to the training-time activations.
- The source of this definition describes the procedure on hidden units and on the input pixels; the forward pass above is written in this wiki's notation for the general layered network, and the source does not state it in symbols.
- Dropout of the weights instead of the units, with each weight dropped independently, is [[DropConnect]]; dropping whole residual blocks at random is stochastic depth. The catalogue lists both as neighbours.
- The condition that a result holds under is usually the presence of dropout at a rate and on which parts of the network: [[Dropout in every layer]] for the mean-field setting, and the rate and the layers are stated by the result that names this definition.