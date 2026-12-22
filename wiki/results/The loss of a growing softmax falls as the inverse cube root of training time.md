---
type: result
summary: "When training only has to enlarge the logits of a softmax that should be almost one-hot, gradient flow lets their scale grow as the cube root of time and the loss falls as the inverse cube root, whatever the spectrum of the data."
rigor: heuristic
provenance: published
source: "[[liu2026emergent]]"
locator: "Section 3, Eqs. (9) to (12); Appendices B.1, B.2 and B.4"
assumes: ["[[A softmax whose logits are proportional to those of its teacher]]", "[[Inputs with a positive density of ties between the two largest logits]]", "[[A loss between probabilities that is finite, regular and Lipschitz]]", "[[Gradient flow (definition)]]"]
uses: ["[[Every regular loss of an aligned softmax falls as one over the scale of its logits]]"]
shows: ["[[Neural scaling laws]]"]
explains: ["[[Neural scaling laws]]"]
quantity: ["[[Population risk]]"]
independent-of: [architecture]
architectures: ["[[Transformers]]"]
about: ["[[Predicting scaling exponents from data]]"]
review: draft
---

Let one softmax of a network be aligned with a much colder teacher, and let the rest of the network have converged. Suppose that the coldness $\beta_t$ of the softmax follows gradient flow on the loss as if it were the only parameter. Then

$$\beta_t \asymp t^{1/3}, \qquad R(t) \asymp t^{-1/3},$$

for times at which $\beta_t$ is large and still much smaller than the coldness $\beta^\star$ of the teacher. Here $t$ is the time of gradient flow, which is the sum of the learning rates of the steps. If several softmax modules have to become cold, each adds a term of this order.

```quote
If $\beta$ follows gradient flow effectively, the gradient is $\Theta(\beta^{-2})$ and time integral yields $\beta=\Theta(\tau^{1/3})$, which leads to $L=\Theta(\tau^{-1/3})$.
```

> [!notation]
> - $\beta_t$ — the coldness of the softmax at time $t$: the standard deviation of its logits.

## Derivation

In the source. [[Every regular loss of an aligned softmax falls as one over the scale of its logits]] gives a gradient of order $\beta^{-2}$. Then $\mathrm{d}\beta/\mathrm{d}t \asymp \beta^{-2}$, so $\beta^3$ grows in proportion to $t$, and the loss is of order $1/\beta$. Two steps are not derived. That the student is aligned before its scale has grown much is taken from earlier work on one softmax layer. That everything but the scale stands still at late times is read from simulations of a small model with one gate and one output layer (Figs. 2 and 3).

## Remarks

- **The exponent does not depend on the data**, as long as there are near ties. This sets it apart from the laws in which a power-law spectrum fixes the exponent, such as [[The cross-entropy of softmax regression on power-law classes falls as a power of time until a time set by the noise]]. There the classes are learned one after another, and here one scale grows for all inputs together.
- **Time and data.** If every example is used once and the learning-rate schedule keeps its shape, the summed learning rate is proportional to the number of training tokens. The source therefore reads the law also as an exponent of $1/3$ in the amount of data, and compares it with the exponents 0.28 to 0.37 that others fitted to the Chinchilla data (Section 5).
- The law ends when $\beta_t$ comes near $\beta^\star$.
- The derivation leaves out the noise of the gradient, the optimizer and the phase in which the directions are learned. In the toy model the exponent is compared with a line of slope $-1/3$, for gradient descent and for Adam (Figs. 1 to 3; Appendix A.3).
- [[The loss of Pythia and OLMo-2 models above a fitted floor falls with an exponent near one third in training time]] is the test on language models.
