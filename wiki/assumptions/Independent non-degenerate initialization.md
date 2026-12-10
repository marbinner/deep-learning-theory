---
type: assumption
summary: The weights and biases of the network have a joint density with respect to Lebesgue measure, and every collection of biases has a conditional density; this holds at initialization for independent draws from distributions with densities.
axis: initialization
source: "[[hanin2019complexity]]"
locator: "the two density assumptions stated before Theorem 3"
review: draft
---

The initialization of a network satisfies **A1** and **A2** of [[hanin2019complexity]]:

- **A1.** The conditional distribution of any collection of biases, given all the other weights and biases, has a density with respect to Lebesgue measure on $\mathbb{R}^k$, where $k$ biases are indexed by the neurons they belong to.
- **A2.** The joint distribution of all the weights has a density with respect to Lebesgue measure on $\mathbb{R}^{p}$, where $p$ is the number of weights. The wiki already reserves $p$ for the number of trainable parameters, which is what the number of weights is here, so no new symbol is introduced.

```quote
- A1:

The conditional distribution of any collection of biases $b_{z_{1}},\ldots,b_{z_{k}}$, given all the other weights and biases, has a density $\rho_{b_{z_{1}},\ldots,b_{z_{k}}}(b_{1},\ldots,b_{k})$ with respect to Lebesgue measure on ${\mathbb{R}}^{k}$.

- A2:

The joint distribution of all the weights has a density with respect to Lebesgue measure on ${\mathbb{R}}^{\#\text{weights}}$. [...] Assumption (A1) also allows us, in Proposition 11, to apply the co-area formula (29) to compute the expect volume of the set of inputs where a given collection of neurons turn on/off.
```

## Remarks

- The source indexes the biases by the neuron they belong to, writing `b_{z}` for the bias of a neuron; this wiki writes the bias of layer $l$ as $b^{(l)}$. The source's index runs over neurons, not layers, so no wiki-wide symbol matches it and the statement above keeps the source's meaning without its symbols. The number of weights is `#\text{weights}` in the source and $p$ here.
- The two assumptions hold in particular when the weights and biases are independent with marginal distributions that have a density; the source says they can be viewed as a non-degeneracy assumption, and that A1 lets it apply the co-area formula to compute the expected volume of the set of inputs where a given collection of neurons turns on or off.
- They are satisfied by the Gaussian initializations the wiki already records, such as [[Gaussian initialization of a fully connected network]], and by any initialization with a density; they rule out discrete or degenerate draws, such as zero initialization or a weight that is a fixed constant.
- The assumptions are about the initialization only. The source's Theorem 3 holds under them at any time the weights satisfy them, and the source's experiments during training report the same scaling empirically.