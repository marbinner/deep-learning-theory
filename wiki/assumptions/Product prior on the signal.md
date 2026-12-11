---
type: assumption
summary: The entries of the signal are drawn independently from a common distribution, so the prior over the signal is a product over its entries.
axis: target
source: "[[barbier2019optimal]]"
locator: "Supplementary Section 1.1, Eq. (21)"
review: draft
---

The signal $\theta^\star \in \mathbb{R}^d$ has independent entries, each drawn from the same distribution $\mathcal{P}$ on $\mathbb{R}$, so the prior over the signal is the product

$$\mathcal{P}(\mathrm{d}\theta) = \prod_{j=1}^{d} \mathcal{P}(\mathrm{d}\theta_j).$$

This is the prior of the replica formula of [[barbier2019optimal]], and it is the prior for which the free entropy and the replica-symmetric potential are written.

```quote
Denote the prior over the signal as $dP_{0}({\textbf{x}})=\prod_{i=1}^{n}dP_{0}(x_{i})$, and similarly $dP_{A}({\textbf{a}})=\prod_{\mu=1}^{m}dP_{A}({\textbf{a}}_{\mu})$.
```

> [!notation]
> - $\mathcal{P}$ — the distribution of an entry of the signal.
> - $\rho$ — the second moment of an entry of the signal, $\rho = \mathbb{E}\left[(\theta^\star_j)^2\right]$.

## Remarks

- The condition is a condition on the target: it says the entries of the signal are independent and identically distributed. The definition of the generalized linear model does not require it; the phase retrieval results use a signal uniform on the sphere ([[Signal uniform on the sphere]]), whose entries are not independent.
- The source writes the dimension of the signal as `n`; this note writes it $d$.
