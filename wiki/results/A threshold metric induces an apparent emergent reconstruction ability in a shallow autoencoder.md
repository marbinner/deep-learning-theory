---
type: result
summary: Shallow nonlinear autoencoders on CIFAR-100 reconstruct smoothly as the bottleneck grows, but a threshold metric on the squared error reports the same outputs as a sharp new ability.
rigor: empirical
provenance: published
source: "[[schaeffer2023emergent]]"
locator: "Section 5 and Figure 7"
assumes: ["[[CIFAR-100]]", "[[Input reconstruction target]]"]
unreported: [initialization, objective, algorithm]
about: ["[[Origin of abrupt capability transitions]]", "[[Emergence as a metric artifact]]", "[[Emergent capabilities]]"]
shows: ["[[Emergent capabilities]]"]
review: draft
---

A family of shallow — one hidden layer — nonlinear autoencoders is trained on [[CIFAR-100]] images to reproduce its inputs, and its mean squared reconstruction error falls smoothly as the number of bottleneck units grows ([[schaeffer2023emergent]], Figure 7B). The same authors then define, for this demonstration, a metric that counts instead of averaging: the fraction of the test inputs whose squared reconstruction error falls below a threshold $\tau$,

$$\operatorname{Reconstruction}_{\tau} = \frac{1}{N} \sum_{i=1}^{N} \mathbf{1}\{\lVert x_i - \hat x_i \rVert^2 < \tau\},$$

where $\hat x_i$ is the autoencoder's reconstruction of the test input $x_i$. Under this metric, and for particular choices of the threshold, the same family shows a sharp and seemingly unpredictable image-reconstruction ability (Figure 7C) that qualitatively matches a published emergent ability of [[BIG-bench]] (Figure 7A). Nothing about the autoencoders changes between the two panels: the reconstruction error falls smoothly, and the metric is a discontinuous function of it, so the metric turns the smooth fall into a jump.

> [!notation]
> - $N$ — the number of test inputs the metric averages over.
> - $\tau$ — the threshold on the squared reconstruction error that the metric counts.
> - $\operatorname{Reconstruction}_{\tau}$ — the fraction of the test inputs whose squared reconstruction error is below $\tau$; the source writes the threshold as `c`.

```quote
To emphasize that the sharpness of the metric is responsible for emergent abilities, and to show that sharpness extends to metrics beyond Accuracy, we intentionally define a discontinuous metric that measures a network’s ability to reconstruct a dataset as the average number of test data with squared reconstruction error below threshold $c$: [...] The autoencoder family displays smoothly decreasing squared reconstruction error as the number of bottleneck units increases (Fig. 7B). Under our newly defined Reconstructionc metric and for particular choices of $c$, the autoencoder family exhibits a sharp and seemingly unpredictable image reconstruction ability (Fig. 7C) that qualitatively matches published emergent abilities (Fig. 7A).
```

## Method

Empirical. [[schaeffer2023emergent]] train a family of shallow nonlinear autoencoders on [[CIFAR-100]], plot the mean squared reconstruction error against the number of bottleneck units, and then plot the same family under the threshold metric above, for particular thresholds (Section 5 and Figure 7). The paper gives this example together with two others on vision, the Omniglot autoregressive transformers of Section 5 and the MNIST convolutional networks of Appendix B.1; the authors focus on vision tasks because, to the best of their knowledge, abrupt transitions in vision models' capabilities had not been observed.

## Remarks

- On [[Origin of abrupt capability transitions]]: this settles part of the first part of the question in a vision setting: on a family of shallow nonlinear autoencoders trained on [[CIFAR-100]], with the bottleneck width varied and the squared reconstruction error falling smoothly, an intentionally defined threshold metric $\operatorname{Reconstruction}_{\tau}$ turns the same outputs into a sharp, apparently unpredictable ability, so an abrupt jump in a reported capability can be a property of the measurement and not of what the model computes.
- The metric is defined for this demonstration and is not the metric of any published benchmark: the paper says it is defined intentionally, to show that the sharpness can be made to come from the metric.
- The finding is about what a metric does to given outputs, not about what the autoencoders compute: the squared reconstruction error itself falls smoothly under both panels.
- The paper reports the architecture — a shallow, single-hidden-layer nonlinear autoencoder, with the number of bottleneck units the size that is varied — but not the activation, the initialization, the loss or the optimizer, so `initialization`, `objective` and `algorithm` are listed as not reported.
- The source indexes the test data by `n`, writes the reconstruction as `\hat{x}_{n}` and writes the threshold as `c`; this note indexes the test inputs by $i$ and writes the threshold as $\tau$, since `c` is the prefactor of a power law elsewhere in the wiki. `N` keeps the source's meaning: the number of test inputs.
