---
type: assumption
axis: [data, target]
summary: On the unit sphere in three dimensions, a rotated coordinate parity gives the label up to an independent sign.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Draw $n$ independent training pairs and an independent test pair from the same law. Use [[Inputs uniform on the unit sphere|uniform inputs]] on the unit sphere in $\mathbb R^3$. Write $\omega$ for the azimuth of $x$ in the first two coordinates. For a fixed angle $\gamma$ let

$$\psi_\gamma(x)=\operatorname{sign}\big(x_3\sin(2\omega+2\gamma)\big),
\qquad y=Z\psi_\gamma(x),\qquad
Z\in\{-1,1\},\qquad \mathbb E Z=\beta.$$

The random sign is independent of the input and freshly drawn for each pair. The null sets at the poles and sign boundaries can be assigned either sign. At angle zero the rule takes the sign of $x_1x_2x_3$. At $\pi/4$ it takes the sign of $(x_1^2-x_2^2)x_3$. Either rule gives random labels independent of the input when $\beta=0$.

> [!notation]
> - $\omega$, $\gamma$ — azimuth of the input and fixed angle added to it.
> - $\psi_\gamma$ — parity in the rotated coordinates.
> - $\operatorname{sign}$ — sign function, with value one at zero.
> - $Z$, $\beta$ — independent random sign and its mean.
