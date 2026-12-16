---
type: result
summary: Optimizing a deterministic-rescaling proxy for the lifted PAC-Bayes divergence typically halves the bound on MNIST MLPs and a CIFAR-10 CNN, turning some vacuous bounds non-vacuous.
rigor: empirical
provenance: published
source: "[[rouchouse2025nonvacuous]]"
locator: "Section 5.4 and Figure 1"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Stochastic gradient descent (definition)]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
unreported: [objective, initialization, regime]
about: ["[[Flat minima]]", "[[PAC-Bayes bounds]]"]
review: draft
---

The deterministic-rescaling proxy for the lifted PAC-Bayes divergence is evaluated on MNIST MLPs with hidden widths ranging from $25$ thousand to $1.5$ million parameters, trained on $55$ thousand images, and on a CIFAR-10 CNN with about $5.2$ million parameters, trained on $50$ thousand images. For each model the source compares the standard PAC-Bayes bound using the weight-space divergence with its deterministic-rescaling version. Rescaling typically halves the bound and turns some vacuous bounds into non-vacuous ones (Figure 1). The lifted divergence itself is never larger than the weight-space divergence, so the proxy upper-bounds it while remaining tractable.

```quote
We test our proxy on MNIST MLPs (input $784$, output $10$) with varying hidden-layer widths, ranging from $25K$ to $1.5M$ parameters for $55K$ training images, and on a CIFAR-10 CNN with about $5.2$M parameters for $50K$ training images. For each model, we compare the standard PAC-Bayes bound (using $D_{\mathrm{KL}}(Q\|P)$) with its deterministic-rescaling version based on $\inf_{\lambda,\lambda^{\prime}}\,D_{\mathrm{KL}}((\diamond^{\lambda})_{\sharp}Q\,\|\,(\diamond^{\lambda^{\prime}})_{\sharp}P)$.
Figure 1 shows that rescaling typically halves bound values, turning some vacuous bounds into non-vacuous ones. These results confirm that deterministic rescaling can yield tighter and more practical guarantees.
```

## Method

The MNIST models are multilayer perceptrons with input dimension $784$ and output dimension $10$, with hidden widths spanning $25$ thousand to $1.5$ million parameters, trained with SGD (learning rate $0.1$, no weight decay, batch size $256$) on $55$ thousand images. The CIFAR-10 model is a convolutional network with $9$ convolutional layers and $3$ pooling layers and about $5.2$ million parameters, trained with SGD on $50$ thousand images. Each model is trained once; a Gaussian prior and a posterior centered on the trained weights are used, with the posterior standard deviation fixed at $0.03$ for MNIST and swept for CIFAR-10. The source compares McAllester's PAC-Bayes bound with the bound obtained by minimizing the weight-space divergence over deterministic rescaling factors, computed by block coordinate descent.

## Remarks

- The experiments compare bounds for individual trained models; they do not test whether a rescaling-invariant flatness measure predicts test error across optimizers or architectures.
- The exact lifted divergence and the stochastic-rescaling infimum remain computationally hard; the experiments use the deterministic-rescaling proxy, which is an upper bound on the lifted divergence.
