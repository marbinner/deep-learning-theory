---
type: assumption
summary: The activation is Lipschitz and takes the value zero at zero.
axis: architecture
source: "[[trauger2023sequence]]"
locator: "Section 2.6"
implies: ["[[Lipschitz continuous activation]]"]
review: draft
---

The activation $\varphi$ of the model is applied entrywise, is $\kappa$-Lipschitz, and satisfies $\varphi(0)=0$:

$$\lvert\varphi(u)-\varphi(v)\rvert\le\kappa\lvert u-v\rvert\quad\text{for all }u,v\in\mathbb{R},\qquad\varphi(0)=0.$$

```quote
Also, let $\sigma$ be a $L_{\sigma}$ Lipshitz activation function that is applied elementwise and has the property $\sigma(0)=0$.
```

> [!notation]
> - $\kappa$ — the Lipschitz constant of the activation; the source writes `L_\sigma`.
> - $u$, $v$ — two real arguments of the activation.

## Remarks

- The source writes the activation as `\sigma`; this note writes $\varphi$, the wiki's symbol for the activation, and writes its Lipschitz constant $\kappa$ because $L$ is the depth.
- The source's single-layer theorem uses $\sigma(0)=0$ so that the zero matrix gives the zero function and the Rademacher contraction argument can be applied (Appendix C of [[trauger2023sequence]]); [[edelman2022inductive]] imposes the same condition on the activation in its Definition 3.2.
- The condition is stronger than [[Lipschitz continuous activation]]: a Lipschitz activation that does not vanish at zero meets that assumption and not this one. A constant activation $\varphi\equiv0$ meets this condition and not [[Activation separates values around one half]].
