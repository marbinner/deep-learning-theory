---
type: result
kind: theorem
summary: In the linear self-supervised model, the outer product of the online weights equals the predictor's outer product up to its relative learning rate, plus a term that weight decay removes.
rigor: proved
provenance: published
source: "[[tian2021dynamics]]"
locator: "Theorem 1"
assumes: ["[[Linear self-supervised model with a predictor]]", "[[Stop-gradient prediction loss]]", "[[Gradient flow (definition)]]"]
independent-of: ["data", "target", "initialization", "regime"]
about: ["[[Non-contrastive self-supervised learning]]"]
review: draft
---

In the [[Linear self-supervised model with a predictor]] trained on the [[Stop-gradient prediction loss]] by [[Gradient flow (definition)|gradient flow]] with weight decay of rate $\lambda$, the online weights and the predictor satisfy, at every time $t \ge 0$,

$$W^{(1)}(t)W^{(1)}(t)^\top = \alpha_p^{-1} P(t)^\top P(t) + \mathrm{e}^{-2\lambda t} \Gamma ,$$

where $\Gamma$ is a symmetric matrix that depends only on the initialization of $W^{(1)}$ and of $P$. With positive weight decay the last term vanishes, and then $W^{(1)}W^{(1)\top} = \alpha_p^{-1} P^\top P$ in the limit: what the predictor learns, the online network learns too.

```quote
Completely independent of the particular dynamics of $W_{a}$ in Eqn. 4, the update rules (Eqn. 2 and Eqn. 3) possess the invariance

$$W(t)W^{\intercal}(t)=\alpha^{-1}_{p}W_{p}^{\intercal}(t)W_{p}(t)+e^{-2\eta t}C,$$

where $C$ is a symmetric matrix that depends only on the initialization of $W$ and $W_{p}$.
```

> [!notation]
> - $\alpha_p$ — the learning rate of the predictor relative to that of the online network.
> - $\Gamma$ — the symmetric matrix fixed by the initialization of the online weights and the predictor in the balance identity.

## Proof

The source proves it in Appendix A. It combines the two update rules so that the terms that depend on the data cancel, and multiplies by $\mathrm{e}^{2\lambda t}$; then one side is the derivative of $\mathrm{e}^{2\lambda t} W^{(1)} W^{(1)\top}$ and the other that of $\alpha_p^{-1}\mathrm{e}^{2\lambda t} P^\top P$, so the two differ by a constant matrix $\Gamma$ fixed at $t = 0$.

## Remarks

- The source writes the weight decay rate as `\eta`, the online weights as `W` and the target weights as `W_a`; this wiki writes $\lambda$ and $W^{(1)}$, because $\eta$ is the learning rate and $W^{(l)}$ is a layer's weight matrix.
- The source states the identity for any dynamics of the target network: "completely independent of the particular dynamics of `W_a`" (Theorem 1). The copy used in the SimSiam case and the exponential moving average of BYOL both leave it unchanged.
- The identity is what makes the predictor useful beyond its own output: the online network's outer product, which fixes the geometry of its embeddings, is tied to the predictor's, so the predictor cannot carry the match between the two branches alone.
- With weight decay the term fixed by the initialization fades, and the balance becomes exact in the limit; without it the initial difference persists.
