---
type: result
summary: In small tanh networks trained by SGD on a synthetic binary task, the layers first increase their information about the label and then, for much longer, decrease their information about the input.
rigor: empirical
provenance: published
source: "[[shwartz2017opening]]"
locator: "Section 3.4, Figure 3"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]", "[[Spherically symmetric binary task on twelve binary inputs]]"]
uses: ["[[Information bottleneck objective]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Information bottleneck]]"]
review: draft
---

In a fully connected feed-forward network with tanh hidden units, trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on the [[cross-entropy loss]] with [[no explicit regularization|no explicit regularization]], and observed on the [[Spherically symmetric binary task on twelve binary inputs|spherically symmetric binary task]], the layers follow two phases in the plane whose coordinates are $\mathrm{I}(A;Z_i)$ and $\mathrm{I}(Z_i;Y)$ for layer $Z_i$:

1. a short **fitting phase**, in which the information about the label $Y$ grows;
2. a much longer **compression phase**, in which the information about the input $A$ falls; the paper reports that the information about the label may also fall in this phase, and for the smallest training sample it does.

The networks had up to seven hidden layers of widths 12-10-7-5-4-3-2, except that the Figure 3 experiments used a network of widths 12-10-8-6-4-2; those experiments used training samples of 5%, 45% and 85% of the 4096 input patterns, and a further experiment with six hidden layers used samples from 3% to 85% (Section 3.9). Each run was repeated 50 times with randomized initializations. The two phases were visible at each of these three sample sizes, and the transition between them coincided with the change of the stochastic gradients from a drift with a large mean to a diffusion with large fluctuations.

```quote
On the right are the average network layers trajectories, when trained on random labeled samples of 85% of the patterns, and on the left the same trajectories when under-trained on samples of only 5% of the patterns. The middle depicts an intermediate stage with samples of 45% of the data. Note that the mutual information is calculated with the full rule distribution, thus $I(T;Y)$ corresponds to the test, or generalization, error.
The two optimization phases are clearly visible in all cases. During the fast - ERM - phase, which takes a few hundred epochs, the layers increase the information on the labels (increase $I_{Y}$) while preserving the DPI order (lower layers have higher information). In the second and much longer training phase the layers’ information on the input, $I_{X}$, decreases and the layers lose irrelevant information until convergence (the yellow points).
We call this phase the representation compression phase.
```

## Method

The networks are fully connected with tanh hidden units, trained by SGD on cross-entropy with no explicit regularization; the general setup allows up to seven hidden layers of widths 12-10-7-5-4-3-2 (Section 3.1), and the Figure 3 experiments use widths 12-10-8-6-4-2. The inputs are the 4096 patterns of the [[Spherically symmetric binary task on twelve binary inputs|symmetric binary task]], and the label distribution is the noisy rule of that task, not a deterministic function of the input. Each layer is treated as one random variable, and its mutual information with the input and with the label is estimated by binning the arctan of each unit's activation into 30 equal intervals between $-1$ and $1$ and computing the plug-in estimate over the 4096 equally likely patterns. The reported curves average 50 runs with different random initializations and different random training samples; the source does not report the distribution of the initialization. The paper reports the two phases for training samples of 5%, 45% and 85% of the patterns and for a non-symmetric committee machine as well (Sections 3.4 and 4). Section 3.9 varies the sample size from 3% to 85% in a network with six hidden layers and reports where the layers converge, not the two phases.

## Remarks

- The paper says the same two-phase behaviour "should be verified on larger problems" (Section 3.4); this note states the observation for the small networks and the synthetic task that were run, and no more.
- The paper reads the compression phase as a stochastic relaxation of SGD. The observation of the phase and that explanation are separate: the explanation is not tested by the layer trajectories alone, and [[A zero-error classifier cannot trade prediction for compression across layers]] gives a setting in which a strict trade-off is impossible.
- The mutual information is estimated by a fixed binning of the activations. [[geiger2021information]] reviews evidence that such estimates depend on the binning and on the activation function and need not track the information-theoretic quantity; the observation above is therefore about the estimated coordinates, as the source measures them.