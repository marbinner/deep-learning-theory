---
type: assumption
axis: initialization
summary: The first attention layer starts at zero, so it attends evenly, and the token matrix of the second starts at a small positive multiple of the identity.
source: "[[nichani2024transformers]]"
locator: "Section 4.1; size of the start in Appendix D.5, Lemma 6"
implies: ["[[Token matrix held at a small multiple of the identity]]"]
review: draft
---

Training of [[Two attention layers reduced to a position matrix and a token matrix|two attention layers with a position matrix and a token matrix]] starts at

$$A^{(1)}=0,\qquad A^{(2)}=\beta_0 I_q ,$$

where $\beta_0>0$ is small, at most a constant times $T_{\mathrm{eff}}^{-3/2}$, with $T_{\mathrm{eff}}$ the [[Effective sequence length far above the alphabet size|effective sequence length]]. At this start every position attends evenly to all positions up to itself.

```quote
The model is initialized at $A^{(1)}=0_{T\times T},A^{(2)}=\beta_{0}I_{S\times S}$ for small initialization scale $\beta_{0}$.
```

> [!notation]
> - $\beta_0$ — the size of the token matrix at the start.

## Remarks

- The source says only that $\beta_0$ is small where it describes the training. The bound is in the proof.
- The start is one point and not a random draw. The token matrix already points in the right direction: it prefers a match of equal symbols.
- It is not [[Zero initialization]]. With $A^{(2)}=0$ the second layer would ignore what the first one copies, and the first layer would have no gradient.
