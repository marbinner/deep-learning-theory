---
type: result
summary: "In a two-layer linear network trained with label noise along the data modes, the strength of each mode has an exact solution, and a mode of the data that is weaker than half the learning rate times the noise variance dies out."
rigor: proved
kind: theorem
provenance: published
source: "[[chen2023stochastic]]"
locator: "Theorem 6.1 and Corollary 6.1, proofs in Appendix I.2"
assumes: ["[[Deep linear network (definition)]]", "[[Whitened inputs]]", "[[Label noise aligned with the data modes of a two-layer linear network]]", "[[Balanced start of a two-layer linear network along the data modes]]", "[[Squared loss]]"]
independent-of: [target, regime]
shows: ["[[Low-rank bias]]"]
uses: ["[[Input-output correlation matrix]]", "[[Stochastically attractive invariant set]]"]
models: ["[[Deep linear network]]"]
about: ["[[Stochastic collapse]]", "[[Label noise and implicit regularization]]", "[[Learning dynamics of deep linear networks]]"]
review: draft
---

Train a [[Deep linear network (definition)|linear network]] with two weight matrices on [[Whitened inputs|whitened inputs]] with the [[Squared loss|squared loss]]. Let $s_\alpha>0$ be the strength of mode $\alpha$ of the data, a singular value of the [[Input-output correlation matrix|input-output correlation matrix]], and let $\hat s_\alpha(t)$ be the strength of the same mode in the student map $W^{(2)}W^{(1)}$. Let the network [[Balanced start of a two-layer linear network along the data modes|start balanced and along the data modes]], and let training be the diffusion model of gradient descent with [[Label noise aligned with the data modes of a two-layer linear network|label noise of size $\zeta$ along the data modes]]. Then every mode evolves on its own, by

$$\mathrm{d}\hat s_\alpha=2\hat s_\alpha\Bigl(s_\alpha+\tfrac12\eta\zeta^2-\hat s_\alpha\Bigr)\mathrm{d}t+2\sqrt{\eta}\,\zeta\,\hat s_\alpha\,\mathrm{d}Z_t ,$$

and for all $t\ge0$

$$\hat s_\alpha(t)=\frac{G_\alpha(t)}{\hat s_\alpha(0)^{-1}+2\int_0^tG_\alpha(\tau)\,\mathrm{d}\tau},$$

where $G_\alpha(t)=\exp\bigl((2s_\alpha-\eta\zeta^2)\,t+2\sqrt{\eta}\,\zeta\,Z_t\bigr)$.

For a start $\hat s_\alpha(0)\to0$, the ratio $\hat s_\alpha(t)/\hat s_\alpha(0)$ tends to $G_\alpha(t)$ almost surely, at every fixed $t$. So a weak mode with $s_\alpha<\frac12\eta\zeta^2$ shrinks although the loss alone would make it grow, and a mode with $s_\alpha>\frac12\eta\zeta^2$ grows from a small start.

```quote
Under assumptions A1 - A4, the dynamics of $\hat{s}_{i}(t)$ given by Eq. 7 are governed by the stochastic process, [...] In the limit $\hat{s}_{i}(0)\rightarrow 0$, for any $t>0$, then [...] First, if $\tilde{s}_{i}<\frac{\eta\zeta^{2}}{2}$, the distribution will exhibit stochastic collapse, converging to a delta distribution at the origin
```

> [!notation]
> - $\alpha$ — the index of a mode of the data.
> - $s_\alpha$ — the strength of mode $\alpha$ in the data.
> - $\hat s_\alpha(t)$ — the strength of mode $\alpha$ in the student map at time $t$.
> - $\zeta$ — the size of the label noise on a mode.
> - $Z_t$ — a standard Wiener process; every mode has its own.
> - $G_\alpha(t)$ — the factor by which a very weak mode has grown at time $t$.
> - $\tau$ — an earlier time, integrated over.

## Proof

Appendix I.2. The three conditions make the matrices diagonal in the data modes at all times, so each mode has one weight per layer, and the two are equal. Itô's formula gives the equation for $\hat s_\alpha$. Its inverse $1/\hat s_\alpha$ follows a linear stochastic differential equation, which has an explicit solution.

## Remarks

- **What happens at long times.** Since $\hat s_\alpha(t)\le\hat s_\alpha(0)\,G_\alpha(t)$, a mode with $s_\alpha<\frac12\eta\zeta^2$ tends to zero almost surely from every start, not only from a small one. This consequence is drawn by this note from the formula. For $s_\alpha>\frac12\eta\zeta^2$ the source gives a stationary density proportional to $\hat s^{\,s_\alpha/(\eta\zeta^2)-3/2}\exp(-\hat s/(\eta\zeta^2))$ (Corollary I.1). Its most likely value is $s_\alpha-\frac32\eta\zeta^2$ if that is positive, and $0$ otherwise.
- **The learning rate and the noise act through their product** $\eta\zeta^2$. After a drop of the learning rate a mode that was dying can start to grow. It then takes longer the smaller it has become. The source uses this to explain why a long phase with a large learning rate can help generalization.
- **The passage to continuous time is not proved.** The theorem is exact for the stochastic differential equation. The equation is an approximation to gradient descent at a small learning rate, while the effect is large only if $\eta\zeta^2$ is comparable with $s_\alpha$.
- **The noise and the start are chosen to fit the data.** With ordinary label noise, or with a random start, the modes interact. The source tests its predictions in simulations that meet the conditions, with 64 inputs and outputs (Figure 5). In a further simulation the noise comes from the batches and not from the labels, and smaller batches give a lower test loss (Figure 11). The theorem does not cover that case.
- [[The mode amplitudes of a deep linear network under stochastic gradient descent obey decoupled scalar stochastic differential equations]] has equations of the same kind for the noise of batches, at any depth, and assumes balance and alignment at all times.
