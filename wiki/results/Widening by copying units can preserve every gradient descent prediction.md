---
type: result
summary: "For a two-layer network with inverse square root output scaling, copying each unit preserves gradient descent if its readout is divided by the square root of the copy count and its hidden step is multiplied by that count."
kind: theorem
rigor: proved
assumes: ["[[Separate learning rates for the hidden layer and readout on a rotated triple]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Use [[Separate learning rates for the hidden layer and readout on a rotated triple]]. Take any positive integer $k$. Replace each of the $m$ units by $k$ identical copies of its hidden weight and bias, dividing its initial readout by $\sqrt{k}$. Use the same readout step $\eta$ and multiply the hidden step $\eta_1$ by $k$.

In exact arithmetic the two networks have the same predictions on **every** input at every update. This also holds when the common training labels are changed at any specified updates.

## Proof

For one unit write $\alpha_j=\sqrt m\,a_j$ and $\xi_j(x)=w_j^\top x/\sqrt d+b_j$. Then

$$g(x)=\frac1m\sum_j \alpha_j\varphi(\xi_j(x)).$$

At one update let $r_i=y_i-g(x_i)$ and use the training average over $i$. Direct differentiation of half the mean squared error gives the increments

$$\Delta \alpha_j=\eta\,\frac1n\sum_i r_i\varphi(\xi_j(x_i)),$$

$$\Delta(w_j,b_j)=\frac{\eta_1}{m}\,\alpha_j\frac1n\sum_i r_i
\varphi'(\xi_j(x_i))(x_i/\sqrt d,1).$$

At width $km$ the corresponding $\alpha_j$ of each copy starts at the original value. The prediction is an average with each summand repeated equally often. Thus the residuals agree. The two updates for each copy are the original updates, since $k\eta_1/(km)=\eta_1/m$. Induct on the number of updates. ∎

> [!notation]
> - $\alpha_j$, $\xi_j$, $r_i$, $\Delta$ — scaled readout, preactivation including bias, label residual and simultaneous increment.

## Remarks

The identity holds on any common sample in this parameterization. At a fixed common step for both layers, changing the number of units changes the multiplier of the hidden update. Holding both multipliers fixed isolates a different question, the effect of adding independently initialized units. See [[simon2026there]] (Sections 2.2 and 2.4 and Open Direction 5) for the broader question about finite networks and limits. This calculation gives a control for [[Predicting when widening helps on a noisy rotated triple]].
