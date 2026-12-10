---
type: paper
title: "Dense Associative Memory for Pattern Recognition"
authors: [Dmitry Krotov, John J. Hopfield]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016), 1172–1180"
arxiv: "1606.01164"
summary: 'Proposes dense associative memories with energy functions of high powers of the pattern overlaps, which store many more patterns than the network has neurons, and shows their duality with a neural network with one hidden layer.'
review: draft
---

## What it shows

- Proposes a family of associative memories whose energy is a sum over stored patterns of a function of the overlap with each pattern, $E = -\sum_{\mu} F\bigl(\sum_i \xi_i^\mu s_i\bigr)$, whose capacity grows as a power of the number of neurons when $F$ grows fast enough; for $F(x) = x^n$ the network stores of order $N^{n-1}$ patterns.
- Shows that the one-step update of a dense associative memory is a feedforward network with one hidden layer, the activation from the visible to the hidden layer being the derivative of the energy and the hidden units the memories; the XOR example and MNIST digit classification illustrate the duality.
- Reports that the memory can store and retrieve patterns that are not orthogonal, and illustrates the transition between the feature regime and the prototype regime as the degree $n$ of the interaction grows.
- Notes that for $n = 2$ the dense memory reduces to the standard model of associative memory of [[hopfield1982]], with the energy $E = -\frac{1}{2}\sum_{i,j} \sigma_i T_{ij} \sigma_j$ and the outer-product weights $T_{ij} = \sum_\mu \xi^\mu_i \xi^\mu_j$, and recovers the capacity figure $0.14 N$ of that model.

## Limits

- The capacity figures are computed in the limit of large $n$ and of interactions strong enough that the retrieval reduces to a single dominant term; the paper does not give a finite-$n$ threshold theorem.
- The duality with neural networks is a correspondence of update rules and of energy functions, not a training result: the weights are set from the stored patterns by a rule, and in the MNIST classification example they are learned by backpropagation.

> [!notation]
> - $N$ — the number of neurons of a network.
> - $M$ — the number of stored patterns of a network.
> - $Q$ — the number of stored memories of a dense associative memory: the number of hidden units of the network it is dual to.
> - $E$ — the energy of a network: the function that the dynamics of the states decreases.
> - $F$ — the interaction function of the energy of a dense associative memory: the function that the energy sums over the patterns.
> - $s_i$ — the state of neuron $i$ of a network with binary states: $+1$ or $-1$.
> - $\xi^\mu_i$ — the $i$th component of stored pattern $\mu$: the state of the pattern at neuron $i$, which shapes the weights through $T_{ij} = \sum_\mu \xi^\mu_i \xi^\mu_j$.
> - $\mu$ — an index over the stored patterns.
> - $T_{ij}$ — the weight between neurons $i$ and $j$ of a dense associative memory: the sum over stored patterns of the products of their components, $T_{ij} = \sum_\mu \xi^\mu_i \xi^\mu_j$.
> - $g$ — the activation function of the hidden layer of the network that a dense associative memory is dual to.