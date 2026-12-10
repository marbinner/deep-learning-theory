---
type: result
summary: The depth scale of the backpropagated signal is minus one over the logarithm of the stretch factor, so gradients vanish over that depth in the ordered phase and explode over it in the chaotic phase.
rigor: heuristic
provenance: published
source: "[[schoenholz2017deep]]"
locator: "Section 4, Eq. (16) and the three regimes after it"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Wide hidden layers]]", "[[Bounded activation]]", "[[Asymptotic depth]]"]
independent-of: [data, target, objective, algorithm]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Edge of chaos]]", "[[Vanishing and exploding gradients]]"]
review: draft
---

Under [[Gaussian initialization of a fully connected network|Gaussian weights and biases]], in the [[wide hidden layers|limit of large width]] and at [[asymptotic depth]], in the mean-field approximation that treats the weights of the forward pass as independent of those of the backward pass, the mean squared signal that backpropagation carries into layer $l$ of a network of constant width obeys

$$\tilde q_l = \tilde q_L \, \mathrm{e}^{-(L-l)/\xi_\nabla}, \qquad \xi_\nabla^{-1} = -\log \chi_1,$$

where $\tilde q_L$ is the value at the output and $\chi_1$ is the [[stretch factor]]. The gradient depth scale $\xi_\nabla$ is positive in the ordered phase, where $\chi_1 < 1$, and negative in the chaotic phase, where $\chi_1 > 1$.

Consequently there are three regimes. In the ordered phase gradients vanish over the depth $\lvert \xi_\nabla \rvert$. At the edge of chaos, where $\chi_1 \to 1$, the scale diverges and gradients are stable at any depth. In the chaotic phase gradients explode over the depth $\lvert \xi_\nabla \rvert$.

> [!notation]
> - $\tilde q_l$ — the mean squared signal that backpropagation carries into layer $l$.
> - $\xi_\nabla$ — the gradient depth scale.

```quote
Note that here $\xi_{{}_{\nabla}}^{-1}=-\log\chi_{1}$ both above and below the transition. It follows that $\xi_{{}_{\nabla}}$ can be both positive and negative. We conclude that there should be three distinct regimes for the gradients. [...] In the ordered phase, $\chi_{1}<1$ and so $\xi_{{}_{\nabla}}>0$. We therefore expect gradients to vanish over a depth $|\xi_{{}_{\nabla}}|$. [...] At criticality, $\chi_{1}\to 1$ and so $\xi_{{}_{\nabla}}\to\infty$. Here gradients should be stable regardless of depth. [...] In the chaotic phase, $\chi_{1}>1$ and so $\xi_{{}_{\nabla}}<0$. It follows that in this regime gradients should explode over a depth $|\xi_{{}_{\nabla}}|$.
```

## Derivation

The source derives a recursion for the variance of the backpropagated error, Eq. (15) of Section 4, in Appendix 7.7, and keeps the leading term in the distance from the output. The recursion multiplies by the stretch factor at every layer, which gives the exponential above. The derivation treats the weights of the forward pass as independent of those of the backward pass, an approximation the source compares to feedback alignment (Section 4). The paper checks the prediction against a 240-layer network of width 300 with a cross-entropy loss on MNIST, over weight variances from 1 to 4 (Figure 4).

## Remarks

- The source's symbol for the mean squared error at layer $l$ is `\tilde q_{aa}^{\ l}`; this note writes $\tilde q_l$.
- The three regimes are the forward-pass regimes read backwards: the ordered phase is where signals of nearby inputs converge, and it is also where gradients vanish. The coincidence is the point of the gradient analysis.
- The statement is about the scale of the gradient of the loss with respect to a weight in a layer of a random network at initialization. It does not say that a trained network in the ordered phase cannot learn, only that the signal that backpropagation carries decays exponentially with depth before training.
