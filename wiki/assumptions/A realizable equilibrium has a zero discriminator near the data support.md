---
type: assumption
summary: At the equilibrium, some generator parameters reproduce the data distribution and the discriminator is zero in a neighborhood of the data's support.
axis: [data, objective]
source: "[[mescheder2018which]]"
locator: "Assumption I"
review: draft
---

There is an equilibrium point $(v^\star,u^\star)$ of the regularized training dynamics at which the generator reproduces the data distribution and the discriminator is identically zero in a neighborhood of the support of the data:

$$\mathcal{G}_{v^\star}=\mathcal{D}, \qquad D_{u^\star}(x)=0\quad\text{for all }x\text{ in some neighborhood of }\operatorname{supp}\mathcal{D}.$$

```quote
#### Assumption I .

We have $p_{\theta^{*}}=p_{\mathcal{D}}$ and
$D_{\psi^{*}}(x)=0$ in some local neighborhood of $\supp p_{\mathcal{D}}$.
```

> [!notation]
> - $v^\star$ — the generator parameters at the equilibrium; the source writes them `\theta^{*}`.
> - $u^\star$ — the discriminator parameters at the equilibrium; the source writes them `\psi^{*}`.
> - $\mathcal{G}_{v^\star}$ — the distribution of the generator's samples at $v^\star$; the source writes it `p_{\theta^{*}}`.
> - $D$ — the discriminator: the map from the data space to $[0,1]$.
> - $\operatorname{supp}\mathcal{D}$ — the support of the data distribution.

## Remarks

- The source states this as Assumption I of its general convergence result. It combines realizability of the data distribution by the generator with the equilibrium condition on the discriminator; it is one of the assumptions under which [[Zero-centered gradient penalties make GAN training converge to the equilibrium manifold]] holds.
- The zero-discriminator condition is in a neighborhood of the data support, not only on the support, because the gradient penalty and the Jacobian at equilibrium are evaluated near the support.
- On the Dirac-GAN this assumption fails for every nonzero generator parameter, because the generator's point mass never equals the point mass at zero unless the generator parameter is zero; that is the gap the counterexample exploits.
