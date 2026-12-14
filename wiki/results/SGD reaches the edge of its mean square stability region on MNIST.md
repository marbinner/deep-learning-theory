---
type: result
summary: In the source's MNIST experiment, the minima reached at batch sizes one and two lie at the edge of the mean square stability region, and the sharpness approaches two over the step size as the batch grows.
rigor: empirical
provenance: published
source: "[[mulayoff2024exact]]"
locator: "Section 4, Figures 1 and 2, and Appendix K"
assumes: ["[[MNIST]]", "[[Squared loss]]", "[[Stochastic gradient descent (definition)]]", "[[Fully connected ReLU network with a linear readout]]", "[[Large initial weights]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Linear stability of minima under SGD]]"]
review: draft
---

The source trains [[Fully connected ReLU network with a linear readout|fully connected ReLU networks with a linear readout]] with one hidden layer of $1024$ units and $807{,}940$ parameters, on $1024$ examples of [[MNIST]] drawn from four classes, each class labeled by a one-hot vector, with the [[Squared loss|squared loss]] and no softmax. Every run starts from the same parameters, the weights being a standard initialization multiplied by $15$, and the learning rate is raised from a small value to its final value by a warm-up. Training is by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with batch sizes from $1$ to $128$ and step sizes over the range considered, and a run has converged when the loss stays below $10^{-6}$ for $200$ epochs.

In the minima that the runs reach, the source reports two patterns. At batch sizes $1$ and $2$, the optimized lower bound on the generalized sharpness coincides with $2/\eta$ over a wide range of step sizes, so the runs converged at the edge of their mean square stability region. As the batch size grows to $32$ and above, the curve of the sharpness of the minima against the step size nearly coincides with the curve of $2/\eta$ that full-batch gradient descent gives.

```quote
We see that for $B~=~1$ and $B=2$, the gap between $2/\eta$ (red) and the optimized bound (27) (purple) upon convergence is small. [...] Since the generalized sharpness ${\lambda_{\max}({\boldsymbol{C}}^{\dagger}{\boldsymbol{D}})}$ must reside between those two curves, we can deduce two things: (a) Our theory correctly predicts the stability threshold, while SGD converged at the edge of stability (as designed in our experiment);
```

## Method

The dataset is the MNIST training set, restricted to four classes with $256$ examples of each, $1024$ examples in all. The network has one hidden layer of $1024$ ReLU units with biases and an output of one coordinate per class; the initial weights are a standard torch initialization multiplied by $15$, and all runs share the same initial point. The objective is the squared loss on one-hot labels, evaluated without a softmax. The optimizer is stochastic gradient descent, with the step size raised from a small value to its final value in a warm-up and then held fixed. The source runs a step size and a batch size together and plots the sharpness of the minimum; the figures show batch sizes $1, 2, 4, 8, 16, 32$ (Figure 2), and Appendix K adds $64$ and $128$ (Figure 3). A run is kept if the loss stays below $10^{-6}$ for $200$ consecutive epochs within $4 \cdot 10^4$ epochs, and is removed from the plots otherwise. For the minima reached, the source computes the sharpness $\lambda_{\max}(H)$ and two lower bounds on the generalized sharpness, and compares them with $2/\eta$. The generalized sharpness itself is not computed.

## Remarks

- The experiment is designed to reach the stability boundary rather than to sample a typical run: the large initialization makes the minimum nearest the start unstable, and the warm-up moves the run out of the unstable region, so the run settles as close to the threshold as the optimization allows. The source says that its theory correctly predicts the threshold in this setting, and that the runs converged at the edge of stability.
- The comparison at large batches is a comparison of two curves rather than of two numbers: the source reports that the sharpness curves of the minima nearly coincide with the full-batch value from batch size $32$ upward, and shows the same trend against the batch size at three fixed step sizes.
- The source reports the sharpness of the minima, not the generalized sharpness, for the second pattern. The first pattern is read from a lower bound that the paper optimizes numerically, which it says may not have found the global maximum for every pair of parameters; the coincidence of that bound with $2/\eta$ is what places the runs at the edge, and the bound itself is not the threshold.
- The setting names no model system, and the architecture and the initialization are those of the source's experiment. The sizes of the network and the number of epochs are in the Method above and are not conditions on the setup.