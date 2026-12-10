---
type: result
summary: In a wide fully connected network at initialization, the error signal backpropagated to a layer shrinks with depth in the ordered phase, stays constant at the order-to-chaos transition, and grows in the chaotic phase.
rigor: heuristic
provenance: published
source: "[[schoenholz2017deep]]"
locator: "Section 4, eqs. (15) and (16)"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Wide hidden layers]]"]
independent-of: [data, target, objective, algorithm]
quantity: ["[[Gradient depth scale]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let a fully connected network of constant width have $L$ layers with the [[Gaussian initialization of a fully connected network|Gaussian initialization]] of its weights and biases, let every hidden width be large ([[Wide hidden layers]]), and let the weights used in the backward pass be independent of those used in the forward pass. Then the [[Gradient depth scale|gradient depth scale]] $\xi_\nabla$ obeys

$$\xi_\nabla^{-1} = -\log \chi_1 ,$$

so the error signal carried back to layer $l$ obeys

$$\tilde q^{(l)} = \tilde q^{(L)}\, \mathrm{e}^{-(L-l)/\xi_\nabla} .$$

There are three cases:

- In the ordered phase, $\chi_1 < 1$ and $\xi_\nabla > 0$: the error signal vanishes over a depth $|\xi_\nabla|$.
- At the order-to-chaos transition, $\chi_1 \to 1$ and $\xi_\nabla \to \infty$: the error signal is stable whatever the depth.
- In the chaotic phase, $\chi_1 > 1$ and $\xi_\nabla < 0$: the error signal grows over a depth $|\xi_\nabla|$.

```quote
Note that here $\xi_{{}_{\nabla}}^{-1}=-\log\chi_{1}$ both above and below the transition. It follows that $\xi_{{}_{\nabla}}$ can be both positive and negative. We conclude that there should be three distinct regimes for the gradients.

- 1.

In the ordered phase, $\chi_{1}<1$ and so $\xi_{{}_{\nabla}}>0$. We therefore expect gradients to vanish over a depth $|\xi_{{}_{\nabla}}|$.

- 2.

At criticality, $\chi_{1}\to 1$ and so $\xi_{{}_{\nabla}}\to\infty$. Here gradients should be stable regardless of depth.

- 3.

In the chaotic phase, $\chi_{1}>1$ and so $\xi_{{}_{\nabla}}<0$. It follows that in this regime gradients should explode over a depth $|\xi_{{}_{\nabla}}|$.
```

## Derivation

The source writes the backpropagation equations, takes the mean-field average of the square of the error signal, and arrives at the recurrence $\tilde q^{(l)} = \tilde q^{(l+1)} (m_{l+1}/m_l) \chi_1$ (Appendix 7.7), whose coefficient is the same slope that governs the forward correlations. For constant widths the ratio of widths is one, and the exponential solution follows. The derivation needs the additional approximation that the weights in the backward pass are drawn independently of those in the forward pass, which the source compares to work on feedback alignment.

## Remarks

- The source measures the prediction on a random network of depth $240$ and width $300$ with a cross-entropy loss on MNIST, and reports an exponential layer-by-layer gradient norm over many orders of magnitude, with the ordered and chaotic phases on the two sides of the transition (Section 4 and fig. 4). That measurement is not part of this statement.
- The loss enters the derivation only through the error signal at the output layer, and the depth scale does not depend on its form; the source states the recurrence for a general loss.
- In the ordered phase the source describes the vanishing as the cause of the long-observed vanishing-gradient phenomenon; the statement itself is about one random network at initialization, not about a trained one.
