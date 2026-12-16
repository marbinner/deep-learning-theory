---
type: assumption
summary: The log-Sobolev constant of the proximal Gibbs measure at temperature tau is at least a constant times exp(-alpha-star over tau) for all positive temperatures.
axis: objective
source: "[[chizat2022mean]]"
locator: "Section 4, Theorem 4.1 and its proof"
review: draft
---

There are constants $C>0$ and $\alpha^\star>0$ such that the log-Sobolev constant $\kappa_\tau$ of the proximal Gibbs measure at every temperature $\tau>0$ satisfies

$$\kappa_\tau\ge C\mathrm{e}^{-\alpha^\star/\tau}.$$

Along the logarithmic schedule with time-dependent temperature, this is the lower bound $\kappa_{\tau_t}\ge C t^{-\alpha^\star/\alpha}$ up to the same constants used in the proof of the annealed theorem, written in the source as $C_0t^{-\alpha^\star/\alpha}$.

> [!notation]
> - $\kappa$ — the log-Sobolev constant of the proximal Gibbs measure; its subscript is the temperature.
> - $\tau$ — the temperature.
> - $C$ — a positive constant in the lower bound.
> - $\alpha$ — the parameter of the lower bound, with a starred superscript for its exponent.

```quote
where we used $\tau_{t}=\alpha/\log(t)$, $\tau^{\prime}_{t}=-\alpha/(t(\log t)^{2})$ and $\rho_{\tau_{t}}\geq C_{0}t^{-\alpha^{*}/\alpha}$. In passing, the first inequality in the above display guarantees that $F_{\tau_{t}}(\mu_{t})-F_{\tau_{t}}(\mu_{\tau_{t}}^{*})$ remains finite at all time because $\log\tau_{t}\in\mathcal{C}^{1}$, which justifies the fact that we can consider only $t$ large enough in the rest of the proof.
```

## Remarks

- The source writes the log-Sobolev constant as `\rho_\tau`, its constants as `C_0` and `\alpha^*`, and the temperature as `\tau`; this note writes the constant as $\kappa_\tau$, the positive constant as $C$, and uses $\alpha^\star$ for the exponent, because the letter rho is the probability distribution in the wiki and an asterisk is written as a star in the wiki's formulas.
- Since the time-dependent temperature equals $\alpha/\log t$ for large $t$, the bound used in the source, `\kappa_\tau\ge C_0t^{-\alpha^*/\alpha}`, is the same as $\kappa_\tau\ge C\mathrm{e}^{-\alpha^\star/\tau}$ at that temperature; the statement above is the general form in the source's Theorem 4.1. The source says this kind of lower bound is natural from the Holley–Stroock criterion, and that Proposition 5.1 supplies one for the two-layer risk with the loss derivative bounded or with bounded conditional mean.
