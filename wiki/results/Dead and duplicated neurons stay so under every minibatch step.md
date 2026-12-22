---
type: result
summary: "A hidden neuron whose incoming and outgoing weights are zero stays so under every minibatch step if the activation vanishes at zero, and two neurons of one layer with equal weights stay equal for any activation."
rigor: proved
kind: proposition
provenance: published
source: "[[chen2023stochastic]]"
locator: "Propositions 3.1 and 3.2, proofs in Appendix B.1"
assumes: ["[[Activation that vanishes at zero]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, objective, regime]
shows: ["[[Invariant set of stochastic gradient descent]]"]
uses: ["[[Permutation symmetry of a neural network]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Stochastic collapse]]", "[[Symmetries of the loss landscape]]"]
review: draft
---

Take a feedforward network trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on any training sample and any loss that is differentiable in the output. Two kinds of sets are [[Invariant set of stochastic gradient descent|invariant sets of stochastic gradient descent]], for every batch size, learning rate and sequence of batches.

1. **A dead neuron.** Fix one hidden neuron. If the [[Activation that vanishes at zero|activation vanishes at zero]], the set of weights for which the incoming weights, the bias and the outgoing weights of this neuron are all zero is invariant.
2. **Two equal neurons.** Fix two hidden neurons of the same layer. The set of weights for which the two have the same incoming weights, the same bias and the same outgoing weights is invariant. This needs no condition on the activation.

A fully connected network of depth $L$ and width $m$ has $(L-1)\,m$ sets of the first kind and $(L-1)\,m(m-1)/2$ of the second.

```quote
If the nonlinearity $\sigma$ is origin-passing ($\sigma(0)=0$), then the axial subspace [...] is an invariant set. [...] Consider two hidden neurons $p,q$ within the same layer $l$ of a feed-forward neural network.
```

## Proof

Appendix B.1, by writing out the gradient of the loss on one example. The gradient of an outgoing weight of a neuron is proportional to the output of the neuron, which is zero for a dead one. The gradients of its incoming weights and bias are proportional to its outgoing weights, which are zero too. For two equal neurons all these gradients are equal. The sets are also instances of [[The fixed set of a reflection symmetry of every example's loss is preserved by every minibatch step]]: the first reflection flips the sign of all weights of the neuron, and the second exchanges the two neurons.

## Remarks

- **What such a set is.** A dead neuron can be deleted, and two equal neurons can be merged into one with twice the outgoing weights. So the weights in such a set compute a function that a smaller network computes.
- **All weights of the neuron count.** A neuron with zero outgoing weights and nonzero incoming weights does not stay so, because the gradient of its outgoing weights is not zero.
- With a residual connection the conditions have to hold at every layer that the connection joins (Propositions H.1 and H.2 of the source).
- A network with ReLU activations has further invariant sets, which the source leaves for later work (Section 7).
- **Where it does not apply.** The statement is about minibatch steps as defined above. Batch normalization, which mixes the examples of a batch, and dropout, which treats the neurons of a layer differently at random, are not covered by the proof. The source used neither in its VGG-16. This is a reading of this note.
