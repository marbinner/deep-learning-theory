---
type: result
summary: In a two-layer ReLU network that groks sparse parity, six or eight neurons grow quickly in norm just before the transition and then account for the whole network's predictions.
rigor: empirical
provenance: published
source: "[[merrill2023tale]]"
locator: "Sections 3 to 3.3 and Figures 2, 3 and 5"
assumes: ["[[Sparse parity (definition)]]", "[[Two-layer ReLU network with a bias and an unnormalized readout]]", "[[Linear hinge loss]]", "[[Stochastic gradient descent (definition)]]", "[[Weight decay (definition)]]"]
models: ["[[Sparse parity]]", "[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, regime]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]"]
supports: ["[[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]]", "[[Delayed generalization is due to the late discovery of a good subnetwork]]"]
review: draft
---

A two-layer ReLU network of width 1000 is trained on 1000 samples of the parity of 3 bits out of 40, with [[Stochastic gradient descent (definition)|stochastic gradient descent]], the [[linear hinge loss]] and [[Weight decay (definition)|weight decay]]. It groks, both in accuracy and in loss.

- At the transition, the number of neurons needed to reproduce the network's predictions falls by orders of magnitude, to 6, 6, 6, 8 and 8 in five runs.
- These neurons have a similar average norm to the rest until slightly before the transition. Then their norm grows rapidly.
- At the transition they alone come to give the predictions of the full network, and the predictions of the remaining neurons get worse. The neurons that were active while the network only fitted the training set die out.

```quote
We see in Figure 2 that our sparse parity task indeed displays grokking, both in accuracy and loss. [...] We find that the 3 networks have similar average norm up to a point slightly before the grokking phase transition, at which the generalizing subnetwork norm begins to grow rapidly. [...] The grokking phase transition corresponds to these networks emerging to fully explain network predictions, and we believe this is likely a causal effect of norm growth. [...] The fact that the performance of its complement degrades after grokking supports the conclusion that the sparse network is “competing” with another network to inform model predictions
```

## Method

Training uses batches of 32, a constant learning rate of 0.1 and weight decay 0.01, with margin 1 in the loss. The paper writes weight decay as a penalty on the norm of all parameters. Each network is trained five times, with new seeds for the training set and for training, and one fixed test set of 100 points. To find the small set of neurons in the trained network, the authors remove the neurons with the smallest incoming weights for as long as the predictions of the network do not change. They then follow three groups through the whole of training: these neurons, all the others, and a random group of the same size. For each group they record the average norm and how often it alone gives the prediction of the full network on the test set. The findings repeat at weight decay 0.001 and for the parity of 4 bits (Appendix C).

## Remarks

- That the growth in norm causes the transition is the authors' belief. No experiment changes the norm of the neurons from outside. They attribute the drop in the number of active neurons directly to the penalty on the norm, which takes effect once the data term of the loss is almost zero (Section 3.1).
- The authors say that the network before the transition "is not exactly memorizing": on modular addition its accuracy is above chance, at the level that swapping the two summands gives (Section 3.3).
- For [[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]] the result shows norm moving from one group of neurons to another, in another task and with another loss and optimizer. The hinge loss lies outside the setting for which that explanation is stated. The norm that each group needs for a given output is not measured.
- For [[Delayed generalization is due to the late discovery of a good subnetwork]] the result bears only on the claim that a subnetwork takes over at the transition. The authors name growth in norm as the likely cause of it, which that explanation does not.
