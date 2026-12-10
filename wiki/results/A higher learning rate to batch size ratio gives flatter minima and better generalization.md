---
type: result
summary: On Fashion-MNIST, 4-layer batch-normalized ReLU networks trained by SGD end in minima whose Hessian is smaller, and whose validation accuracy is higher, as the ratio of learning rate to batch size grows.
rigor: empirical
provenance: published
source: "[[jastrzebski2018three]]"
locator: "Section 3.2, Figure 3"
assumes: ["[[Fashion-MNIST classification]]", "[[Stochastic gradient descent (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [objective, initialization]
shows: ["[[Flatness (definition)]]"]
quantity: ["[[Sharpness (definition)]]"]
about: ["[[Implicit regularization of SGD]]"]
review: draft
---

Train 4-layer batch-normalized ReLU multilayer perceptrons on Fashion-MNIST for 300 epochs with [[Stochastic gradient descent (definition)|stochastic gradient descent]], over a grid of learning rates $\eta$ from $5\times10^{-3}$ to $10^{-1}$ and batch sizes $B$ from 25 to 1000, keeping the models that reach about 100% training accuracy. At the endpoint, both the largest eigenvalue of the Hessian and its Frobenius norm decrease as $\eta/B$ grows, and the validation accuracy rises with it: a higher ratio gives flatter minima and better generalization on this grid.

```quote
We trained a series of 4-layer batch-normalized ReLU MLPs on Fashion-MNIST Xiao et al. (2017) with different $\eta,S$ [...] Each experiment was run for $300$ epochs. Models reaching an accuracy of approximately $100\%$ on the training set were selected. [...] Fig. 3(a) and Fig. 3(b) show the values of these quantities for minima obtained by SGD for different $\frac{\eta}{S}$, with $\eta\in[5e-3,1e-1]$ and $S\in[25,1000]$. As $\frac{\eta}{S}$ grows, the norm of the Hessian at the minimum decreases, suggesting that higher values of $\frac{\eta}{S}$ push the optimization towards flatter regions. Figure 3(c) shows the results from exploring the impact of $\frac{\eta}{S}$ on the final validation performance, which confirms that better generalization correlates with higher values of $\frac{\eta}{S}$. Taken together, Fig. 3(a), Fig. 3(b) and Fig. 3(c) imply that as $\frac{\eta}{S}$ increases, SGD finds wider regions which correlate well with better [...]
```

## Method

The networks have four layers with batch normalization and ReLU activations. The grid has learning rates in $[5\times10^{-3},10^{-1}]$ and batch sizes in $[25,1000]$, each run for 300 epochs, and the models kept are those that reach about 100% accuracy on the training set. The curvature at the endpoint is measured by the largest eigenvalue of the Hessian and by its Frobenius norm, approximated by finite differences; the paper uses these in place of the trace of the Hessian because computing enough eigenvalues for the trace is too expensive. The validation accuracy is measured on the Fashion-MNIST validation set. The paper reports the three quantities as functions of $\eta/S$ over the grid, not a fit.

## Remarks

- The paper writes the batch size as `S`; it is $B$ here.
- This is a measurement of correlation over a grid of hyperparameters: it does not show that changing the ratio causes the change in curvature, and it does not separate the effect of the ratio from the effects of the learning rate and the batch size individually beyond the grid.
- The paper reports the same direction of effect in a second experiment, on an MLP on MNIST with 25% and 50% of the labels replaced at random: a higher ratio gives better generalization after the training set has been memorized (Section 3.4, Figure 6).
