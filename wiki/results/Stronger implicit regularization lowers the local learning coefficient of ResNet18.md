---
type: result
summary: On CIFAR-10, ResNet18 trained with a higher learning rate, a smaller batch size or a larger momentum has a lower estimated local learning coefficient and a higher test accuracy.
rigor: empirical
provenance: published
source: "[[lau2024local]]"
locator: "Section 5.2 and Figure 1, Appendix K"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[L2 regularization (definition)]]", "[[Stochastic gradient descent (definition)]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization]
uses: ["[[Local learning coefficient estimator (definition)]]"]
quantity: ["[[Local learning coefficient (definition)]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Local learning coefficient]]", "[[Implicit regularization of SGD]]"]
review: draft
---

Train ResNet18, a [[Convolutional networks|convolutional network]], on [[CIFAR-10]] with the [[Cross-entropy loss|cross-entropy loss]] by [[Stochastic gradient descent (definition)|stochastic gradient descent]], and estimate the [[Local learning coefficient (definition)|local learning coefficient]] at evenly spaced checkpoints. Vary one optimizer setting at a time: the learning rate over $0.005$ to $0.2$, the batch size over $16$ to $1{,}024$, and the momentum over $0$ to $0.9$.

In each sweep the estimated coefficient is lower for the settings that apply stronger implicit regularization — a higher learning rate, a smaller batch size, a higher momentum — and the test accuracy is higher. The training loss reaches zero in most runs and does not distinguish the settings. The paper reports very similar conclusions when the learning-rate and batch-size sweeps are repeated with momentum $0.9$ (Figure K.1), and that stronger explicit L2 regularization is accompanied by a lower estimated coefficient (Figure K.2); the L2 term is added to the training loss, while the SGLD estimation uses the original cross-entropy loss without the added term (Appendix K.2).

```quote
We perform experiments on ResNet18 trained on CIFAR10 and show the results in Figure 1. We see that the training loss reaches zero in most instances and therefore on its own cannot distinguish between the effect of the implicit regularization. In contrast, we see that there is a consistent pattern of “stronger implicit regularization = higher test accuracy = lower LLC". Specifically, higher learning rate, lower batch size, higher momentum all apply stronger implicit regularization which is reflected in lower LLC. Full experimental details can be found in Appendix K. Note that in Figures 1 we employed SGD without momentum in the top two rows. We repeat the experiments in these top two rows for SGD with momentum; the associated results in Figure K.1 support very similar conclusions. We also conducted some explicit regularization experiments involving L2 regularization (Figure K.2 in Appendix K) and again conclude that stronger regularization is accompanied by lower LLC.
```

## Method

The network is ResNet18 and the dataset is CIFAR-10 with its standard train and test split. Each sweep changes one setting and holds the others fixed. The learning rate takes the values $0.005$, $0.05$, $0.01$, $0.1$ and $0.2$, with a batch of $512$, no momentum, and $30{,}000$ iterations; the batch size takes the values $16$, $32$, $64$, $128$, $256$, $512$ and $1{,}024$, with a learning rate of $0.01$, no momentum, and $100{,}000$ iterations; the momentum takes $0.0$ to $0.9$ in steps of $0.1$, with a learning rate of $0.05$, a batch of $512$, and $20{,}000$ iterations. The estimate is computed every $1{,}000$ iterations in the learning-rate and momentum sweeps and every $2{,}500$ in the batch-size sweep, by stochastic-gradient Langevin dynamics with step size $2 \times 10^{-7}$, a chain of $3{,}000$ or $2{,}500$ steps, a batch of $2{,}048$, localization scale $\gamma = 1$, and the last ten percent of the chain after a burn-in of ninety percent. Each configuration is repeated with five random seeds, and the error bars are ninety-five percent confidence intervals over the five.

## Remarks

- No theoretical value of the coefficient is known for ResNet18, so the comparison is between runs of the same model and dataset, not against a known coefficient. The paper states that the estimates are useful as relative values in a shared context (Section 5.2).
- These are separate sweeps: the paper states that it does not look at interactions between the learning rate, the batch size and the momentum (Section 5.2).
- The finding is a correlation across training configurations between the strength of the implicit regularization, the estimated coefficient and the test accuracy; the paper does not show that a lower coefficient causes the higher accuracy. It states that whether the connection between the coefficient and generalization continues to hold outside the Bayesian setting is unknown (Appendix E).
- Some estimates are negative or come from divergent chains and are removed by hand; the paper reports that this is rare and widens the error bars (Appendix K).
