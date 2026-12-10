---
type: result
summary: In networks of one hidden layer trained on downsampled MNIST from a thousand initializations, the losses at the solutions concentrate as the layer widens, and training and test loss decorrelate.
rigor: empirical
provenance: published
source: "[[choromanska2015loss]]"
locator: "Section 5, Section 5.3 and Table 1"
assumes: ["[[MNIST downsampled to ten by ten]]", "[[Initialization uniform in the unit cube]]", "[[Stochastic gradient descent (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [objective, architecture]
about: ["[[Spin-glass models of loss landscapes]]"]
review: draft
---

One thousand networks with one hidden layer of $m$ units, for $m\in\{25,50,100,250,500\}$, are each trained for $200$ epochs by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with a decaying learning rate, from a separate draw of [[Initialization uniform in the unit cube|an initialization uniform in the unit cube]], on [[MNIST downsampled to ten by ten]]. The scaled test loss at the solutions, which is the test loss divided by an exponential of a power of the width fitted to its mean, has a distribution that becomes more concentrated as $m$ grows, so that the poor minima are found in a smaller share of the runs for a wider network. The Pearson correlation between the training and the test loss at the solutions falls with the width, from $0.76$ at $25$ units to $0.41$ at $500$ (Table 1). The same concentration with size is reported for the spherical spin glass, whose dimension is varied from $25$ to $500$.

```quote
For the spin-glasses (left plot), we see that for small values of $\Lambda$, we obtain poor local minima on many experiments, while for larger values of $\Lambda$ the distribution becomes increasingly concentrated around the energy barrier where local minima have high quality. [...] We see that qualitatively the distribution of losses for the neural network experiments (right plot) exhibits similar behavior. Even after scaling, the variance decreases with higher network sizes.
```

> [!notation]
> - $\alpha$, $\beta$ — the two constants of the exponential of a power of the width, $\exp(\alpha m^{\beta})$, fitted to the mean loss.

## Method

In [[choromanska2015loss]], Section 5.1. For the networks: $1000$ runs for each of the five widths, $200$ epochs of stochastic gradient descent with a decaying learning rate, an initialization drawn uniformly from the unit cube, and the input images downsampled to $10\times10$. The losses are scaled by dividing each by $\exp(\alpha m^{\beta})$, where $\alpha$ and $\beta$ are fitted to the mean loss against the width, so that the distributions of different widths can be compared; the source says that the scaling is empirical and gives no law for it. For $m\in\{10,25,50,100\}$ the index of every solution is computed from the eigenvalues of the Hessian, with eigenvalues of magnitude below $0.001$ set to zero, and the solutions are reported to be local minima or saddles whose normalised index is of order $0.01$ (Section 5.1). The spin-glass runs are the same experiment on the Hamiltonian, for dimensions from $25$ to $500$, with $1000$ initial points drawn on the sphere and stochastic gradient descent to a minimum (Section 5.1).

## Remarks

- The source does not say which loss the networks are trained on, and this note records that as unreported rather than guessing it.
- The source does not report the activation of the experimental networks either. The rectified linear units belong to the theoretical model of Section 3.1; Section 5.1 gives the depth and the width of the networks and nothing about the activation, and the finding is recorded with the architecture under `unreported` for that reason.
- The scaling of the loss with the width is fitted, not derived: it is $\exp(\alpha m^{\beta})$ for fitted constants, and the source uses it only to put the distributions of different widths on one axis.
- The finding is about the loss at the solutions and not about the landscape directly: the runs sample the minima that the optimizer reaches from a uniform start, and the source reads the concentration as evidence that the landscape of a large network resembles the Hamiltonian of the spin glass, which is the statement of [[The loss of a fully decoupled rectifier network is the Hamiltonian of a spherical spin glass]].
- The two experiments are not the same experiment: the spin glass is a random function and the networks are trained on data. What is compared is the shape of the distribution of the losses at the solutions, not a number.
