---
type: result
summary: On CIFAR-10, over 2187 convolutional networks, the spectral bound has a Kendall rank correlation of minus 0.537 with the generalization gap, negative within every hyperparameter axis.
rigor: empirical
provenance: published
source: "[[jiang2020fantastic]]"
locator: "Section 4.2 and Table 2"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
uses: ["[[Generalization gap (definition)]]"]
about: ["[[Norm-based generalization bounds]]"]
review: draft
---

On [[CIFAR-10]], over 2187 [[Convolutional networks|convolutional networks]] trained by varying seven hyperparameters with three values each, the spectral bound of the form proved by [[bartlett2017spectrally]] and [[neyshabur2018pacbayes]], with the origin as the reference matrix and the constants of its convolutional version, has Kendall rank correlation $\tau = -0.537$ with the [[Generalization gap (definition)|generalization gap]] and granulated Kendall coefficient $\Psi = -0.434$. The correlation is negative within each of the seven hyperparameter axes — batch size, dropout, learning rate, depth, optimizer, weight decay and width — and strongest with depth, where $\tau = -0.908$.

```quote
The most surprising observation here is that the spectral complexity is strongly negatively correlated with generalization, and negatively correlated with changes within every hyperparameter type. Most notably, it has strong negative correlation with the depth of the network, which may suggest that the largest singular values are not sufficient to capture the capacity of the model.
```

> [!notation]
> - $\tau$ — Kendall's rank correlation coefficient between a complexity measure and the generalization gap over the trained models; the source writes `$\tau$` for it.
> - $\Psi$ — the granulated Kendall coefficient: the average, over the seven hyperparameter axes, of the rank correlation within the models that differ in that axis alone; the source writes `$\Psi$` for it.

## Method

The models are Network-in-Network convolutional networks: each block is a $3 \times 3$ convolution with stride two followed by two $1 \times 1$ convolutions, dropout is applied at the end of every block, and a final $1 \times 1$ convolution and a global average pooling produce the ten logits. The seven hyperparameters take three values each: the number of output channels of a block is $192$, $384$ or $768$; the depth is two, four or eight blocks; dropout is $0$, $0.25$ or $0.5$; the batch size is $32$, $64$ or $128$; the weight decay is $0$, $0.0001$ or $0.0005$ ($0.0003$ in place of $0.0005$ for RMSProp); the optimizer is Momentum SGD, Adam or RMSProp, each with its own three learning rates ($0.1$, $0.032$, $0.01$ for Momentum SGD with momentum $0.9$; $0.001$, $3.2 \times 10^{-4}$, $10^{-4}$ for Adam with $10^{-3}$ added to the square root of its second moment; $0.001$, $3.2 \times 10^{-4}$, $10^{-4}$ for RMSProp), and the learning rate is multiplied by $0.1$ at iterations $60{,}000$ and $90{,}000$. Batch normalization is used in every model and is fused into the preceding convolution before any measure is computed. The models are trained on [[CIFAR-10]] with the [[Cross-entropy loss]] until the training cross-entropy reaches $0.01$, with no data augmentation; fewer than 5% of the configurations do not reach it and are discarded. The spectral bound is the measure the source calls `$\mu_{\text{spec-orig}}$`: the product of the squared spectral norms of the layers times the sum over the layers of the squared ratio of the Frobenius norm to the spectral norm, divided by the squared margin, with the constants of the convolutional bound and a failure probability of $0.01$. The correlation is computed over all 2187 models, and the granulated coefficient averages the correlation within each hyperparameter axis. The source repeats the whole study five times and once on SVHN, with more than 10,000 models in all, and reports the same conclusions.

## Remarks

- The finding is a correlation over the models of one architecture family on two image datasets; the paper says that correlation does not establish causation and proposes a conditional-independence test as a partial remedy.
- The source's Table 2 reports that the path norm, another norm-based measure, correlates positively with the generalization gap ($\tau = 0.373$); the failure is not shared by every norm-based measure.
- The source reports the correlation of the spectral bound with the change of each hyperparameter; it does not report a theorem that the bound is loose for these networks, so the finding is an observation about these trained models.
- The initialization of the weights is not reported in the paper; the note lists it as unreported. The optimizers, their learning rates, the batch size, the weight decay and the use of batch normalization are the hyperparameters of this study and are described in the Method rather than named as conditions, since they are settings of one experiment and not conditions another paper could share.
