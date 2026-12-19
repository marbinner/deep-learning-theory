---
type: result
summary: In experiments on six architectures at the edge of stability, the gradient descent central flow tracks the long-term weight-space trajectory, oscillation covariance and time-averaged loss.
rigor: empirical
provenance: published
source: "[[cohen2025understanding]]"
locator: "Section 6 and Section 6.1"
assumes: ["[[Gradient descent (definition)]]", "[[Squared loss]]", "[[Cross-entropy loss]]", "[[A four-class subset of CIFAR-10 with 1,000 training examples]]", "[[A synthetic sorting task with numbers 1 through 4 and sequences of length 8]]", "[[Warm-start initialization from 10 to 15 steps of the optimizer]]", "[[Small-scale networks and datasets in the central flow experiments]]", "[[A Mamba sequence model in the central flow experiments]]"]
architectures: ["[[Convolutional networks]]", "[[Recurrent networks]]", "[[Transformers]]"]
unreported: []
about: ["[[Central flow]]", "[[Interacting unstable directions]]"]
review: draft
---

Full-batch [[Gradient descent (definition)|gradient descent]] is run with a fixed step size and compared with its [[Central flow of gradient descent|central flow]] from the same starting point. The paper reports that the vision models — a convolutional network, a ResNet and a Vision Transformer — on a subset of [[CIFAR-10]], and the sequence models — an LSTM, a sequence Transformer and a Mamba model — on a synthetic sorting task, each with [[Squared loss|squared loss]] and with [[Cross-entropy loss|cross-entropy loss]], the central flow accurately predicts:

- the long-term weight-space trajectory, with distance to the discrete iterates that stays small and is much smaller than the distance of gradient flow;
- the covariance of the oscillations of the discrete iterates around the central flow;
- the time-averaged training loss curve and squared gradient norm curve, computed by Gaussian smoothing of the discrete time series.

The approximation degrades as the learning rate grows large, when higher-order terms matter and at large spikes; the source also reports that non-smooth components such as ReLU or max pooling often break it down, though it is not clear how to quantify smoothness, and that it is generally more accurate for squared loss than cross-entropy loss (Section 6.1).

```quote
Our full experimental results, which can be found in Appendix E, make clear that the central flow can accurately approximate the long-term optimization trajectory in a variety of deep learning settings. We find that the weight-space distance between the discrete optimizer and the central flow generally stays small over time, and is much smaller than the distance between the discrete optimizer and the stable flow baseline. Meanwhile, the network’s predictions under the central flow generally match those of the discrete optimizer, whereas the stable flow takes a different path through function space. The central flow can also accurately predict the time-averaged train loss curve and squared gradient norm curve, as well as the covariance of the discrete optimizer’s oscillations around the central flow.
```

## Method

The six architectures are a four-layer CNN, a 20-layer ResNet with GeLU activations, a depth-3 Vision Transformer, a two-layer LSTM, a four-layer sequence Transformer and a two-layer Mamba model (Appendix B.2). The vision models train on a 1,000-example subset of the first four classes of CIFAR-10, and the sequence models on the synthetic sorting task with numbers 1 through 4 and sequences of length 8 (1,000 examples, except 250 for Mamba; Appendix B.3). Each architecture is run with squared loss and with cross-entropy loss (Section 6). Before the comparison, the discrete optimizer is run for 10-15 steps and its resulting parameters initialize the optimizer, the central flow and the stable flow (Appendix B.1). The central flow is discretized by solving its differential complementarity problem, and Gaussian smoothing is used for the time averages of the discrete iterates (Appendix B.1). The experiments use small-scale networks and datasets because discretizing central flows is costly (Section 6); the numbers of examples, model sizes and learning rates are those reported there.

## Remarks

- The paper's experiments are for deterministic full-batch training and do not include stochastic optimizers or momentum (Section 8). It reports that the analysis for Scalar RMSProp and RMSProp is given separately in Sections 4 and 5.
- The source says there is no evidence that scale fundamentally affects optimization dynamics, but its experiments are small because discretizing the central flow is costly (Section 6); the scaling to larger models is not tested.
- The source notes that the central flow is a theoretical tool and not a practical optimizer, and that an exponential moving average of the iterates is likely a computationally feasible estimate of the time-averaged trajectory (Section 6).
- On [[Interacting unstable directions]]: on the runs the source shows, the number of nonzero eigenvalues of the predicted covariance $\Sigma(t)$ is always the number of Hessian eigenvalues at $2/\eta$ and each predicts the instantaneous variance of the oscillations along its eigenvector — in the annotated ViT run of Figure 48, and on the trajectory of Figures 10 and 11 where that number grows from one to two to three while $\Sigma(t)$ keeps tracking it; the source hedges that predicting this covariance "seems to be sufficient to predict the long-term trajectory of gradient descent", and in this wiki's reading the experiments are the empirical counterpart of the open problem's second point, which asks when the SDCP covariance is the covariance gradient descent actually has — though the problem wants a match across runs in which the number of eigenvalues at the threshold changes, while the source checks the one ViT trajectory of Figures 10 and 11.
