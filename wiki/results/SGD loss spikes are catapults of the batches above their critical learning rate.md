---
type: result
summary: In SGD the spikes of the training loss occur when the learning rate exceeds the critical learning rate of the current batch, and each spike drops the spectral norm of the tangent kernel.
rigor: empirical
provenance: published
source: "[[zhu2024catapults]]"
locator: "Section 3.3"
assumes: ["[[Squared loss]]", "[[Stochastic gradient descent (definition)]]", "[[Batch gradient above the critical learning rate]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
unreported: ["data", "initialization", "target"]
about: ["[[Catapult phase]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

Train a neural network with the [[Squared loss|squared loss]] by mini-batch [[Stochastic gradient descent (definition)|SGD]] at a learning rate $\eta$ larger than the critical learning rate of some batches. The source reports the following, with $\eta_{\mathrm{crit}}(X_{\mathrm{batch}}) \approx B/\lVert K(X_{\mathrm{batch}})\rVert_2$ the critical learning rate of the batch $X_{\mathrm{batch}}$ of $B$ points and $K$ the [[Neural tangent kernel (definition)|tangent kernel]] on it:

- Whenever the training loss increases, the learning rate exceeds the critical learning rate of the current batch, $\eta > \eta_{\mathrm{crit}}(X_{\mathrm{batch}})$: the match rate between loss increases and that event is $97.32 \pm 0.45\%$ for a shallow network, $96.17 \pm 1.46\%$ for a five-layer fully connected network and $94.67 \pm 3.27\%$ for a five-layer convolutional network, on subsets of CIFAR-10, averaged over three independent runs.
- At each spike the spectral norm $\lVert K\rVert_2$ of the tangent kernel drops significantly, while at other steps it mostly increases or stays unchanged; the source reports this for five-layer FCNs, five-layer CNNs, Wide ResNets 10-10 and a ViT-4 on CIFAR-10.
- The spikes occur in the top-1 eigendirection of the tangent kernel: the loss component $\mathcal{L}_{\le 1}$ corresponds to the spikes, while $\mathcal{L}_{> 1}$ decreases nearly monotonically with only small oscillations.

> [!notation]
> - $\Delta\mathcal{L}^t$ — the change of the training loss from step $t$ to step $t+1$, $\Delta\mathcal{L}^t = \mathcal{L}^{t+1}-\mathcal{L}^{t}$.

```quote
In more practical scenarios, we train a shallow network by SGD with mini-batch size $32$, on a subset of CIFAR-10 with training size $128$. [...] Moreover, we show that these spikes in the (total) training loss are caused by large learning rates for batches. Specifically, for the case of $\eta=0.8$, we verify that whenever the (total) training loss increases, the algorithmic learning rate $\eta$ is larger than the critical learning rate ${\eta_{\mathrm{crit}}}(X_{{\mathrm{batch}}})$ for the current batch $X_{{\mathrm{batch}}}$. This phenomenon is further verified for 5-layer FCN and CNN. See Table 2.
```

## Remarks

- The source's account is empirical: it identifies the spikes with catapults by the two signatures above — the batch-level trigger and the drop of $\lVert K\rVert_2$ — and notes that the critical learning rate of a batch is batch dependent, so a fixed learning rate triggers a catapult on the batches whose kernel norm is large.
- The match rates are of the event $\Delta\mathcal{L}^t > 0$ with $\eta > \eta_{\mathrm{crit}}^t(X_{\mathrm{batch}})$ over all steps until convergence of SGD (the source's Table 2).
- The source counts a catapult in SGD as an occurrence of $\eta - \eta_{\mathrm{crit}}(X_{\mathrm{batch}}) > 10^{-8}$, up to the best validation loss or error.
- The source's Remark 3 reports that the increasing phase of a cyclical learning-rate schedule also induces spikes with the same signatures, which the wiki relates to [[Learning rate schedules and warmup]].
- The source expects the spikes to last only a few iterations before returning to their pre-spike levels, because they occur in the top-1 eigendirection where the loss changes fastest (its Remark 2).