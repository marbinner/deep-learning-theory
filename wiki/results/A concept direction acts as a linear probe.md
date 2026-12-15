---
type: result
summary: If a concept has an unembedding direction, then conditioned on the output being one of the concept's two tokens, the log-odds of the two are a positive scale times the projection of the context vector onto that direction.
rigor: proved
kind: theorem
provenance: published
source: "[[park2023linear]]"
locator: "Theorem 2.2"
assumes: ["[[Softmax language model]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Linear representation hypothesis]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the next-token distribution be that of a [[softmax language model]], and let $c$ be a [[concept variable]] with an [[unembedding concept direction]] $\bar g_c$ and counterfactual output pairs $\{v(0), v(1)\}$. Then for every context $x$, conditioned on the next token being one of the two tokens of a pair,

$$\log \frac{\mathbb{P}\bigl(v = v(1) \mid v \in \{v(0), v(1)\}, x\bigr)}{\mathbb{P}\bigl(v = v(0) \mid v \in \{v(0), v(1)\}, x\bigr)} = \alpha \, e(x)^\top \bar g_c,$$

where $\alpha > 0$ almost surely is a function of the pair $\{v(0), v(1)\}$ and not of the context.

```quote
Theorem 2.2 (Measurement Representation) . Let $W$ be a concept, and let $\bar{\gamma}_{W}$ be the unembedding representation of $W$. Then, given any context embedding $\lambda\in\Lambda$, $\displaystyle\logit\mathbb{P}(Y=Y(1)~|~Y\in\{Y(0),Y(1)\},\lambda)=\alpha\lambda^{\top}\bar{\gamma}_{W},$ where $\alpha>0$ (a.s.) is a function of $\{Y(0),Y(1)\}$.
```

## Proof

In the source, by writing out the softmax distribution and cancelling the normalising constants of the two tokens (Appendix B.1). The ratio of the two probabilities is $\exp\bigl(e(x)^\top (g(v(1)) - g(v(0)))\bigr)$; the difference lies in the cone of $\bar g_c$ by the definition of the unembedding direction, and its positive scale is $\alpha$.

## Remarks

The source writes the left-hand side as a logit. The statement here writes it as the logarithm of the ratio of the two probabilities, which is the same quantity.

The direction is the same for every counterfactual pair of the concept, but the scalar $\alpha$ may differ from pair to pair: it is a function of the pair, and the paper does not say what it measures. The source notes that, in this sense, the unembedding representation might be viewed as an ideal probing representation, because it does not incorporate any information about correlated but off-target concepts, which a probe fitted to data could.

The result is about the direction of a linear predictor, not about its accuracy: it says that the log-odds are $\alpha$ times the projection of $e(x)$ onto $\bar g_c$, with $\alpha > 0$ a function of the pair, for any context.
