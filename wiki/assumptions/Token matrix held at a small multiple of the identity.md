---
type: assumption
axis: initialization
summary: The token matrix of the second attention layer is a positive multiple of the identity, small compared with a power of the effective sequence length. The position matrix of the first layer is arbitrary.
source: "[[nichani2024transformers]]"
locator: "Appendix D.5, Lemma 6"
review: draft
---

In [[Two attention layers reduced to a position matrix and a token matrix|two attention layers with a position matrix and a token matrix]], the token matrix is

$$A^{(2)}=\beta_0 I_q ,\qquad 0<\beta_0\le c\,T_{\mathrm{eff}}^{-3/2},$$

where $T_{\mathrm{eff}}$ is the [[Effective sequence length far above the alphabet size|effective sequence length]]. The position matrix $A^{(1)}$ can have any values.

```quote
Next, we show that the true gradient with respect to $A^{(1)}$ can indeed be approximated by this idealized gradient, [...] Let $A^{(2)}=\beta_{0}I$. There exist constants $c_{\gamma,S},C_{\gamma,S}$ such that, if $\beta_{0}\leq c_{\gamma,S}T_{\text{eff}}^{-3/2}$,
```

> [!notation]
> - $\beta_0$ — the size of the token matrix.
> - $c$ — a positive constant that depends on the margin $\gamma$ of the data and on the alphabet size $q$.

## Remarks

- This is where the token matrix starts, and in [[Position matrix trained first and token matrix second with exact gradients|layerwise training]] it stays there for the whole first stage.
