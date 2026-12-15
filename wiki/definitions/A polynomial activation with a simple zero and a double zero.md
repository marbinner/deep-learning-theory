---
type: definition
summary: "A fixed degree-fourteen activation has opposite unit values at two inputs and vanishes to different orders at the starts of two training responses."
kind: object
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Define the following polynomial, with $\beta=2/3$.

$$g(v)=v^2(v-1)(v+\beta)^2(v+2\beta)^2(3-v),\qquad
D=\frac{g(3/2)+g(-1)}{-729g(-1)-g(3/2)/64},$$

$$\varphi(v)=\frac{g(v)(1+D(2-v)^6)}{g(3/2)(1+D/64)}.$$

Let $C$ be the smallest maximizer of $\varphi$ on $[2,3]$ and let $\kappa=\varphi(C)$. Define two scalar functions for reading out the effect of one weight $1+u$ on two overlapping inputs,

$$P(u)=\varphi(1+u),\qquad T(u)=-\varphi(-\beta(1+u)).$$

> [!notation]
> - $\beta$, $g$, $D$, $v$ — input overlap coefficient, polynomial factor, multiplier and scalar argument.
> - $C$, $\kappa$ — maximizer on the specified interval and its activation.
> - $P$, $T$, $u$ — primary response, negative of the response to the next example and displacement of a scalar weight from one.

## Remarks

The simple zero of $\varphi$ at $1$ lets one example move the weight from the start. The double zero at $-\beta$ makes the change in the next prediction quadratic in this movement. The multiplier sets $P(1/2)=T(1/2)=1$ so that all positions can pass on the same value at interpolation. The remaining double zero at $-2\beta$ helps bound the weights.
