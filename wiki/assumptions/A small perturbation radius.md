---
type: assumption
summary: The radius of the perturbation ball around an input lies below a threshold that the statement using the condition names.
axis: regime
source: "[[deng2020understanding]]"
locator: "Theorem 3.1"
review: draft
---

The radius $\varepsilon$ of the perturbation ball around an input lies below a threshold that depends on the width of the network and that the statement under this condition gives; every larger radius is outside the condition.

```quote
there exists $\varepsilon_{\max}(m)=\Theta\big((\log m)^{-2}\big)$ and $\eta_{\max}(m,\varepsilon)=\min\{\Theta\big((\log m)^{-2}\big),\varepsilon^{2}\}$, if $\varepsilon<\varepsilon_{\max}(m)$, for any $\eta<\eta_{\max}(m,\varepsilon)$, with high probability, in $O(\eta^{-2})$ iterations, projected gradient descent will output a point ${\bm{\delta}}_{t}$ on the sphere which is $O(\eta^{1/2})$ close to some local minimum ${\bm{\delta}}^{*}$.
```

> [!notation]
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.
> - $\mathcal{S}$ — the set of allowed perturbations around an input: the norm ball of radius $\varepsilon$ around $x$ that the adversary may move the input in, written $x + \mathcal{S}$ for the ball itself.

## Remarks

- The threshold is small: it goes to zero as the width grows, so the condition is a small perturbation relative to the scale of the network. The gradient of the loss is non-vanishing on the whole ball along the trajectory because of the bound Lemma A.1 gives on the norm of the gradient of the network, below a positive constant on the whole ball at the radius $\varepsilon<\Theta((\log m)^{-1/2})$; Lemma 4.1's progress inside the ball rests on it.
- The source states a threshold for each part of its proof, and they differ: Theorem 3.1 takes $\varepsilon < \Theta\bigl((\log m)^{-2}\bigr)$, Lemma 4.1 takes $\Theta\bigl((\log m)^{-1/2}\bigr)$, and Lemmas 4.3 and 4.4 take $\Theta\bigl((\log m)^{-1}\bigr)$; Corollary 3.1 takes whatever radius Theorem 3.1 takes, it being stated under the assumptions of that theorem. This note's quote is the statement of Theorem 3.1, which states the $(\log m)^{-2}$ threshold; the statement under the condition that uses this note takes the threshold it needs.
- [[Inputs in the unit box]] fixes the input space and not the radius; this condition is on the radius of the adversary's ball and not on the inputs.
- The source's second result, that the sphere carries a single local optimum with high probability, needs the radius below a second threshold, which its Theorem 5.1 states as existing and does not compute; the proof of Appendix A.6 rests on Lemma 4.4, whose own threshold is $\Theta((\log m)^{-1})$, and Section 5.1.1 reads the concentration as holding at the scale of $\varepsilon$ — the paper's reading of the landscape, not the statement of the threshold.