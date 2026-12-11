---
type: definition
kind: procedure
family: regularizer
summary: "Omits each hidden unit of a network at random with probability one half on every training pass, and halves the outgoing weights at test time."
axis: algorithm
source: "[[hinton2012improving]]"
locator: "The second paragraph of the main text and the paragraph on the mean network"
penalizes: "the co-adaptation of units"
stochastic: yes
review: draft
---

**Dropout** trains a network on a different network at every training case: on each presentation of each training case, each hidden unit is omitted independently with probability one half, so that no hidden unit can rely on the others being present. In its experiments the source also drops a random 20% of the input pixels, and it reports that other dropout probabilities were tried. At test time no unit is omitted: the network is used as a *mean network* that contains all of the hidden units, with their outgoing weights halved to compensate for the fact that twice as many are active.

```quote
Overfitting can be reduced by using “dropout” to prevent complex co-adaptations on the training data. On each presentation of each training case, each hidden unit is randomly omitted from the network with a probability of 0.5, so a hidden unit cannot rely on other hidden units being present. Another way to view the dropout procedure is as a very efficient way of performing model averaging with neural networks. [...] At test time, we use the “mean network” that contains all of the hidden units but with their outgoing weights halved to compensate for the fact that twice as many of them are active.
```

## Remarks

- The source states the procedure for hidden units at one half and, in its experiments, for the input pixels at 0.8 (20% are dropped), and it halves the outgoing weights of the hidden units at test time. It reports that it tried other probabilities (the paragraph after the Reuters results).
- The source calls the test-time network the mean network and notes that for a single hidden layer with a softmax output it is exactly the geometric mean of the label distributions predicted by all $2^{m}$ possible networks, where $m$ is the number of hidden units (the paragraph after the one on stochastic gradient descent).
- Dropout belongs to the algorithm and not to the objective, as [[Note types and properties]] says: it changes which units a pass uses and adds no term to the loss. Its axis is `algorithm` for that reason, although `new` writes `objective` for an entry of this family.
- The source applies dropout to the hidden units of feed-forward networks and to the input pixels, and it uses it to fine-tune pre-trained deep belief nets and deep Boltzmann machines (the MNIST paragraphs and Appendix A).
