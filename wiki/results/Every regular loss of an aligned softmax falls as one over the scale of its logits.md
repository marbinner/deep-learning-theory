---
type: result
summary: "If a softmax already points in the direction of a much colder teacher and the data contain near ties, any regular loss is of the order of one over the standard deviation of its logits, and its gradient of the order of one over the square."
rigor: proved
kind: theorem
provenance: published
source: "[[liu2026emergent]]"
locator: "Theorem 1, Section 3; proof in Appendix B.4"
assumes: ["[[A softmax whose logits are proportional to those of its teacher]]", "[[Inputs with a positive density of ties between the two largest logits]]", "[[A loss between probabilities that is finite, regular and Lipschitz]]"]
independent-of: [architecture, initialization, algorithm]
architectures: ["[[Transformers]]"]
quantity: ["[[Population risk]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

Let a softmax be aligned with its teacher, with the coldness $\beta$, and let $\beta^\star \gg \beta$ be the coldness of the teacher. Let the density of ties be positive at zero, and let the loss be regular and Lipschitz. Write $R(\beta)$ for the loss as a function of the coldness. Then, for all sufficiently large $\beta$,

$$R(\beta) \asymp \frac{1}{\beta}, \qquad \left| \frac{\mathrm{d}R}{\mathrm{d}\beta} \right| \asymp \frac{1}{\beta^2} .$$

```quote
Under the setup (Definition 1), assuming aligned student (Assumption 1) and complex data (Assumption 2), any reasonable loss $L$ (Definition 2) satisfies $L=\Theta(\beta^{-1})$ and $\nabla_{\beta}L=\Theta(\beta^{-2})$ for sufficiently large $\beta$ and $\beta^{*}\gg\beta$.
```

## Proof

In the source, Appendix B.4. The coldness of the teacher is set to infinity, so that it puts all its probability on the largest logit, and the corrections in $\beta/\beta^\star$ are not estimated. The student is wrong only where the gap between its two largest logits is of order $1/\beta$. The Lipschitz property bounds the loss on an input with gap $\Delta$ by a constant times $\exp(-\beta \Delta)$. An integral over the density $\rho$ of the gap then gives $\rho(0)/\beta$ times a constant.

> [!notation]
> - $\Delta$ — the gap between the two largest logits, in units of $\beta$.
> - $\rho$ — the density of the gap over the inputs.

## Remarks

- **There is no training in the theorem.** It gives the loss at a given scale of the logits. What this implies for the course of training is [[The loss of a growing softmax falls as the inverse cube root of training time]], which is not proved.
- The theorem covers a softmax anywhere in the network, if the layers after it have converged: the final loss is then a function $D$ of its probabilities.
- **What the proof leaves out.** It carries the logits below the second in a factor written $1 + O(1)$, which by itself bounds the loss only from above. The lower bound can be seen in another way, which is not in the source. The inputs with a gap below $1/\beta$ have a probability of order $1/\beta$. On them the student leaves at least a fixed share of its probability outside the largest logit, and there a continuous $D$ that vanishes only for equal arguments is at least a positive constant. For the derivative, the source shows the estimate for the part of the loss that comes from the two largest logits, and it gives no argument for the rest.
