---
type: assumption
summary: Both distributions have sub-Gaussian tails with variance parameter tau and a bounded mean norm.
axis: data
source: "[[ji2018minimax]]"
locator: "Section 2.2, Eq. (8)"
review: draft
---

Each of $\mu$ and $\nu$ belongs to the class $\mathcal{P}_{\mathrm{uB}}$: there are constants $\tau > 0$ and $\Gamma > 0$ such that for any vector $a \in \mathbb{R}^d$,

$$\mathbb{E}_{x\sim\mu}\bigl[\exp\bigl(a^\top (x - \mathbb{E}x)\bigr)\bigr] \le \exp\bigl(\lVert a \rVert^2 \tau^2 / 2\bigr), \qquad \lVert \mathbb{E}x \rVert \le \Gamma,$$

and the same holds with $\nu$ in place of $\mu$.

```quote
Specifically, we assume that there exist $\tau>0$ and $\Gamma_{\text{uB}}>0$ such that for any probability measure $\mu\in\mathcal{P}_{\text{uB}}$ and any vector $\mathbf{a}\in\mathbb{R}^{h}$,
$\displaystyle\mathbb{E}_{\mathbf{x}\sim\mu}\,e^{\mathbf{a}^{T}(\mathbf{x}-\mathbb{E}(\mathbf{x}))}\leq e^{\|\mathbf{a}\|^{2}\tau^{2}/2}\,\text{ with }\,0<\tau,\,\|\mathbb{E}(\mathbf{x})\|\leq\Gamma_{\text{uB}}.$
(8)
```

> [!notation]
> - $\mathcal{P}_{\mathrm{uB}}$ — the class of sub-Gaussian distributions with unbounded support and bounded mean norm.
> - $\mu$, $\nu$ — the two distributions compared.
> - $\tau$ — the sub-Gaussian scale of one coordinate, as in the exponential moment bound.
> - $\Gamma$ — the bound on the norm of the mean of each distribution; the source writes it $\Gamma_{\mathrm{uB}}$.
> - $a$ — a vector in $\mathbb{R}^d$ at which the exponential moment is evaluated.

## Remarks

- The source writes the input dimension as `h`; this wiki writes it $d$. The source writes the mean bound as `\Gamma_{\text{uB}}`; this note writes $\Gamma$ and says so here.
- This is the unbounded-support sub-Gaussian class of the source. The source also studies a bounded-support sub-Gaussian class `\mathcal{P}_{\mathrm{B}}`, which is not recorded here.
