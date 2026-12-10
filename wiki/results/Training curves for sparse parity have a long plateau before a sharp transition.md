---
type: result
summary: "In two-layer networks trained on a sparse parity, the validation error stays on a long plateau and then falls sharply."
rigor: empirical
provenance: published
source: "[[barak2022hidden]]"
locator: "Section 3.1 and Appendix C.8"
models: ["[[Two-layer network]]"]
assumes: ["[[Two-layer ReLU network with a bias and an unnormalized readout]]", "[[Sparse parity (definition)]]", "[[Linear hinge loss]]", "[[Stochastic gradient descent (definition)]]", "[[Uniform Xavier initialization]]"]
shows: ["[[Abrupt transitions in training]]"]
review: draft
---

Let a [[Two-layer ReLU network with a bias and an unnormalized readout|two-layer ReLU network with a bias and an unnormalized readout]] be trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Linear hinge loss|linear hinge loss]] and the [[Uniform Xavier initialization|uniform Xavier initialization]] on the $(d,k)$-sparse parity problem, in the online setting with a fresh batch at every step. Its validation error then stays at a sub-optimal value for a long stretch of training and falls sharply to the optimum in a short one, over the range of widths, batch sizes and learning rates that the source reports. Two settings are exceptions: two-layer networks with a polynomial activation of degree $k$ at large width and batch size show no such plateau, and their error falls with a roughly linear slope.

```quote
For almost all of the architectures, we find that that the training curves exhibit phase transitions in terms of running time (and thus, in the online learning setting, dataset size as well): long durations of seemingly no progress, followed by periods of rapid decrease in the validation error. Strikingly, for architectures (v) and (vi), this plateau is absent: the error in the initial phase appears to decrease with a linear slope.
```


## Method

The source trains on the $(d,k)$-parity problem and draws a fresh batch of examples at every step. The training curves of Figure 1 (left) are eight representative configurations on the $(50,3)$-parity problem, not the $d \in \{10,20,30\}$, $k \in \{2,3,4\}$ instances of the convergence-time experiments (Appendix D.1.5). Their learning rates are $0.5$, $0.2$, $0.05$ and $5\times10^{-4}$: they include two-layer ReLU networks of width $10$ or $100$ with batch sizes $32$, $1024$ and $1$, a width-$10$ network with the cubic polynomial activation, width-$1$ networks with a piecewise linear $k$-zigzag activation and with a sinusoidal activation, a degree-$3$ PolyNet and a Transformer, all with the linear hinge loss (Appendix D.1). The set $\{10^{-3},10^{-2},10^{-1},1\}$ is the one searched for the convergence-time experiments of Figure 7, not the rates of these curves. The exception is the two-layer network with the polynomial activation that raises its argument to the power $k$, at widths $100$ and $1000$ (Appendix C.8): its error curves have no plateau, and the source reports that the rate of descent there increases with the width and the batch size.

## Remarks

- The source reports the transition as a property of the running time, and in the online setting of the running time as the number of examples seen.
- The exception is not a different task: the same source measures it on the same parity problem with a polynomial activation.
- The statement is about the shape of the curve, not about its timing; the number of steps to the transition is the subject of [[SGD learns sparse parities on small instances near the statistical-query limit]].