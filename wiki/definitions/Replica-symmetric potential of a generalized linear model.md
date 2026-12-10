---
type: definition
kind: quantity
summary: The single-letter potential of a generalized linear model, with one scalar for the overlap and one for the signal-to-noise ratio of the scalar channel, whose extremum is the free entropy.
source: "[[barbier2019optimal]]"
locator: "Section 2.1, Eqs. (4)–(6)"
uses: ["[[Generalized linear model (definition)]]"]
assumes: ["[[Product prior on the signal]]"]
models: ["[[Generalized linear model]]"]
review: draft
---

In the proportional regime of [[Proportional growth of the sample and the input dimension]], with $\omega = n/d$ samples per dimension, the **replica-symmetric potential** of a [[Generalized linear model (definition)]] with a [[Product prior on the signal|product prior]] is

$$f_{\mathrm{RS}}(q, r) = \psi(r) + \omega\, \Psi(q; \rho) - \frac{r\, q}{2},$$

where $q \in [0, \rho]$ is the overlap and $r \ge 0$ is the signal-to-noise ratio of the scalar Gaussian channel, and the two scalar free entropies are

$$\psi(r) = \mathbb{E} \log \int \mathcal{P}(\mathrm{d}u)\, \exp\left(r\, u\, U + \sqrt{r}\, u\, G - \frac{r\, u^2}{2}\right),$$

$$\Psi(q; \rho) = \mathbb{E} \log \int \frac{1}{\sqrt{2\pi}} \mathrm{e}^{-c^2/2}\, \mathcal{P}_{\mathrm{out}}\left(\tilde Y \,\middle|\, \sqrt{q}\, V + \sqrt{\rho - q}\, c\right) \mathrm{d}c .$$

In $\psi$ the expectation is over $U \sim \mathcal{P}$ and $G \sim \mathcal{N}(0,1)$; in $\Psi$ it is over $V \sim \mathcal{N}(0,1)$ and $\tilde Y \sim \mathcal{P}_{\mathrm{out}}(\cdot \mid \sqrt{q}\,V + \sqrt{\rho - q}\,C)$ with $C \sim \mathcal{N}(0,1)$ independent of $V$. The integral in $\Psi$ is over the standard Gaussian variable $C$, and it is the evidence of $\tilde Y$ given $V$ — the normalizing constant of the posterior over $C$ — not the posterior of $C$. $\mathcal{P}$ and $\mathcal{P}_{\mathrm{out}}$ are the prior and the output channel of the model.

```quote
Our first result is the rigorous determination of the free entropy, in the high-dimensional asymptotic regime $n,m\to\infty$, $m/n\to\alpha$. For a random matrix $\bm{\Phi}$ with independent entries of zero mean and unit variance, for output Y that was generated using (1), and under appropriate technical assumptions stated precisely in section “Methods and proofs”, the free entropy converges in probability to:

$$\displaystyle f_{n}(\mathbf{Y},\bm{\Phi})\equiv\frac{1}{n}\log{\mathcal{Z}(\mathbf{Y},\bm{\Phi})}\xrightarrow[n\to\infty]{\mathbb{P}}{\sup_{q\in[0,\rho]}{\inf_{r\geq 0}}}f_{\mathrm{RS}}(q,r;\rho)$$

(3)

where $\rho\equiv\mathbb{E}_{P_{0}}[(X^{\star})^{2}]$ and where the potential $f_{\mathrm{RS}}(q,r;\rho)$ is

$$f_{\mathrm{RS}}(q,r;\rho)\equiv\psi_{P_{0}}(r)+\alpha\Psi_{P_{\mathrm{out}}}(q;\rho)-rq/2,$$

(4)

$$\psi_{P_{0}}(r)\equiv\mathbb{E}\log\int \mathrm{d}P_{0}(x)\,e^{rxX_{0}+\sqrt{r}xZ_{0}-rx^{2}/2},$$

(5)

$$\Psi_{P_{\mathrm{out}}}(q;\rho)\equiv\mathbb{E}\log\int\mathcal{D}w\,P_{\mathrm{out}}(\tilde{Y}_{0}\mid\sqrt{q}\,V+\sqrt{\rho-q}\,w),$$

(6)
```

> [!notation]
> - $f_{\mathrm{RS}}$ — the replica-symmetric potential of the model.
> - $q$ — the overlap: the correlation per dimension between the signal and a draw from its posterior, $q \in [0, \rho]$.
> - $r$ — the signal-to-noise ratio of the scalar Gaussian channel, $r \ge 0$.
> - $\psi$ — the free entropy of the scalar Gaussian channel, as a function of $r$.
> - $\Psi$ — the free entropy of the scalar output channel, as a function of $q$.
> - $\mathcal{P}$ — the distribution of an entry of the signal.
> - $\mathcal{P}_{\mathrm{out}}$ — the output channel: the conditional distribution of a label given the projection, with density $\mathcal{P}_{\mathrm{out}}(y \mid z)$.
> - $u$ — the integration variable over the prior, a real number.
> - $U$ — a draw from the prior $\mathcal{P}$.
> - $G$ — a standard normal variable of the scalar Gaussian channel.
> - $V$ — a standard normal variable of the scalar output channel, which is known.
> - $C$ — a standard normal variable of the scalar output channel, which is unknown.
> - $c$ — the integration variable over the unknown standard normal variable of the scalar output channel.
> - $\tilde Y$ — a label drawn from the output channel at the argument $\sqrt{q}\,V + \sqrt{\rho - q}\,C$.

## Remarks

- The source writes the ratio of samples to dimension as `\alpha = m/n`; this note writes $\omega = n/d$ with the same meaning, and the sample size $n$ and the dimension $d$ of the wiki.
- The source writes the prior `P_0` and the output channel `P_{\rm out}`; this note writes $\mathcal{P}$ and $\mathcal{P}_{\mathrm{out}}$, since the wiki keeps the blackboard `P` for a probability.
- The potential is defined for any pair $(q, r)$; the free entropy is its supremum over $q$ and infimum over $r$, and the source states that this equals the supremum of the potential over the critical points of the potential, which are the fixed points of the state evolution of generalized approximate message passing ([[barbier2019optimal]], Section 2.1 and Section 4.2.5).
