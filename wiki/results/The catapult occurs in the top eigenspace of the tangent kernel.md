---
type: result
summary: The catapult of gradient descent on a wide network occurs in the top eigenspace of the tangent kernel, its loss component spiking while the rest decreases monotonically; empirical for networks, proved for quadratic models.
rigor: empirical
provenance: published
source: "[[zhu2024catapults]]"
locator: "Section 3.1, Claim 1"
assumes: ["[[Squared loss]]", "[[Gradient descent (definition)]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
unreported: ["data", "initialization", "regime", "target"]
about: ["[[Catapult phase]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

For a wide neural network trained with the [[Squared loss|squared loss]] by full-batch [[Gradient descent (definition)|gradient descent]] at a learning rate above the critical learning rate, the [[Catapult mechanism|catapult]] occurs in the top eigenspace of the [[Neural tangent kernel (definition)|tangent kernel]]: the loss component corresponding to the top-$s$ eigenspace $\mathcal{L}_{\le s}$ has a spike during the catapult, while the loss component in the complementary eigenspace $\mathcal{L}_{> s}$ decreases monotonically. The source reports this for five-layer fully connected and convolutional networks and Wide ResNets 10-10 on CIFAR-10, SVHN and a synthetic dataset, with $s$ a small constant no larger than $10$ in all its experiments, and notes that the top-eigenspace part is proved for quadratic models that approximate wide networks.

> [!notation]
> - $s$ — the number of top eigendirections of the tangent kernel the loss is split into; the source reports $s \le 10$.

```quote
#### Claim 1 .
The catapult occurs in the top eigenspace of the tangent kernel: the loss component corresponding to the top-s eigenspace ${\mathcal{L}}_{\leq s}$ has a spike during the catapult, while the loss component in the complementary eigenspace ${\mathcal{L}}_{>s}$ decreases monotonically.
```

## Remarks

- The source states Claim 1 without a proof and justifies it empirically for networks, citing reference [85] — the quadratic models of [[zhu2024quadratic]] — for the proof on quadratic models; the wiki states that proof as [[The neural quadratic model shows the catapult on several one-dimensional examples]].
- The learning rate cannot be arbitrarily large: the source reports $\eta_{\max} = 2\eta_{\mathrm{crit}}$ for quadratic models and $\eta_{\max} \approx 6\eta_{\mathrm{crit}}$ for ReLU networks, so only the top few eigendirections satisfy $\eta > n/\lambda_i$ for a catapult.
- The decomposition is of the residual $f-y$ onto the eigenvectors of the tangent kernel matrix on the training inputs; the source's Figure 3 shows $\mathcal{L}_{\le 5}$ spiking while $\mathcal{L}_{> 5}$ decreases almost monotonically, for a five-layer FCN and CNN on 128 points of CIFAR-10.
- The same phenomenon holds for multidimensional outputs, which the source reports in its Appendix B (Figure 16).
- The source notes that a concurrent work showed the loss spike in GD is primarily due to the low-frequency component, corroborating the finding through a frequency perspective.