---
type: result
summary: "In the source's width-10 network trained on a sparse parity, the weights at the relevant coordinates move away from their initialization while the loss stays flat, and the loss improves visibly only once they exceed the irrelevant weights."
rigor: empirical
provenance: published
source: "[[barak2022hidden]]"
locator: "Section 5 and Appendix C.3"
models: ["[[Two-layer network]]"]
assumes: ["[[Two-layer ReLU network with a bias and an unnormalized readout]]", "[[Sparse parity (definition)]]", "[[Linear hinge loss]]", "[[Stochastic gradient descent (definition)]]", "[[Uniform Xavier initialization]]"]
about: ["[[Abrupt transitions in training]]"]
review: draft
---

Let a width-$10$ [[Two-layer ReLU network with a bias and an unnormalized readout|two-layer ReLU network with a bias and an unnormalized readout]] be trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Linear hinge loss|linear hinge loss]] and the [[Uniform Xavier initialization|uniform Xavier initialization]] on the $(d,k)$-sparse parity problem, in the online setting with a fresh batch at every step. During the plateau of the loss, the weights at the $k$ relevant coordinates move away from their initialization, and the loss improves visibly only once the relevant weights become larger than all of the irrelevant weights.

```quote
The most direct observation of hidden progress simply comes from the movement of the neurons’ weights at the relevant indices [...] Figure 13 supplements these plots from the main paper with additional plots of weight trajectories, at different batch sizes $B$, as well as a width-10 MLP architecture. As seen in these plots, progress only becomes visible in the loss once the relevant weights become larger than all of the irrelevant weights.
```


## Method

The source plots the trajectory of the first-layer weights of a width-$10$ two-layer network on the $(d,k)$-sparse parity problem, with batch sizes $1$ and $4$, and averages the per-iteration losses over a short window of $16$ and $4$ steps respectively. The weights are coloured by neuron, and the movement at the relevant coordinates is compared with the movement at the irrelevant ones. The source also plots the same quantities for a single sinusoidal neuron with a bias and no second layer, in Figure 3.

## Remarks

- The quantity plotted is the movement of the weights, not the loss or the accuracy; the source uses it as an example of a hidden progress measure, a function of the training state that predicts the time to convergence (Appendix C.3).
- The source does not characterize the dynamics of the weight movement; it reports only that the movement is distinguishable from the maximum of $d$ unbiased random walks while the loss appears flat.
- The statement is about the run the source plotted, not a theorem about every initialization.